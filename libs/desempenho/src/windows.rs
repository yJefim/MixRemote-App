use serde_json::{json, Value};
use std::{ffi::c_void, mem::size_of};
use windows::{
    core::HSTRING,
    Win32::{
        Foundation::{CloseHandle, FILETIME, HANDLE},
        Storage::FileSystem::{
            CreateFileW, GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ,
            FILE_SHARE_WRITE, OPEN_EXISTING,
        },
        System::{
            Ioctl::{
                PropertyStandardQuery, StorageDeviceProperty, StorageDeviceSeekPenaltyProperty, DEVICE_SEEK_PENALTY_DESCRIPTOR,
                DISK_GEOMETRY_EX, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_STORAGE_QUERY_PROPERTY,
                STORAGE_DEVICE_DESCRIPTOR, STORAGE_PROPERTY_ID, STORAGE_PROPERTY_QUERY,
                VOLUME_DISK_EXTENTS,
            },
            SystemInformation::{GetSystemFirmwareTable, GlobalMemoryStatusEx, FIRMWARE_TABLE_PROVIDER, MEMORYSTATUSEX},
            Threading::GetSystemTimes,
            IO::DeviceIoControl,
        },
    },
};

const DISCO_FIXO: u32 = 3;
/// Não vem na biblioteca `windows`.
const IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS: u32 = 0x0056_0000;
const BARRAMENTO_USB: i32 = 7;
const BARRAMENTO_NVME: i32 = 17;

/// Guarda a medida anterior: o uso do processador é a média entre duas coletas.
#[derive(Default)]
pub struct Coletor {
    tempos: Option<(u64, u64)>,
    pentes: Option<Vec<Value>>,
}

impl Coletor {
    pub fn coletar(&mut self) -> Value {
        let tempos = tempos();
        let uso = match (self.tempos, tempos) {
            (Some((parado, total)), Some((p, t))) if t > total => {
                Some(100 - (p.saturating_sub(parado) * 100 / (t - total)).min(100))
            }
            _ => None,
        };
        self.tempos = tempos;
        let (total, livre) = memoria();
        json!({
            "cpu": { "modelo": processador(), "nucleos": num_cpus::get_physical(), "logicos": num_cpus::get(), "uso": uso },
            "memoria": { "total": total, "usada": total.saturating_sub(livre), "pentes": self.pentes.get_or_insert_with(|| super::pentes(&smbios())) },
            "discos": discos(),
        })
    }
}

/// Tempo parado e tempo total do processador.
fn tempos() -> Option<(u64, u64)> {
    let (mut parado, mut nucleo, mut usuario) = (FILETIME::default(), FILETIME::default(), FILETIME::default());
    unsafe { GetSystemTimes(Some(&mut parado), Some(&mut nucleo), Some(&mut usuario)) }.ok()?;
    let n = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    // O tempo do núcleo já inclui o tempo parado.
    Some((n(parado), n(nucleo) + n(usuario)))
}

#[cfg(target_arch = "x86_64")]
fn processador() -> String {
    use std::arch::x86_64::__cpuid;
    #[allow(unused_unsafe)]
    let b: Vec<u8> = unsafe {
        if __cpuid(0x8000_0000).eax < 0x8000_0004 {
            return String::new();
        }
        (0x8000_0002..=0x8000_0004u32)
            .map(|n| __cpuid(n))
            .flat_map(|r| [r.eax, r.ebx, r.ecx, r.edx])
            .flat_map(|x| x.to_le_bytes())
            .collect()
    };
    let nome = String::from_utf8_lossy(&b);
    nome.trim_matches(|c: char| c == '\0' || c.is_whitespace()).to_owned()
}
#[cfg(not(target_arch = "x86_64"))]
fn processador() -> String {
    String::new()
}

fn memoria() -> (u64, u64) {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    match unsafe { GlobalMemoryStatusEx(&mut m) } {
        Ok(()) => (m.ullTotalPhys, m.ullAvailPhys),
        Err(_) => (0, 0),
    }
}

fn smbios() -> Vec<u8> {
    let raw = FIRMWARE_TABLE_PROVIDER(u32::from_be_bytes(*b"RSMB"));
    let n = unsafe { GetSystemFirmwareTable(raw, 0, None) };
    let mut b = vec![0u8; n as usize];
    let lido = unsafe { GetSystemFirmwareTable(raw, 0, Some(&mut b)) };
    if n == 0 || lido > n {
        return Vec::new();
    }
    // Oito bytes de cabeçalho do Windows antes da tabela.
    b.split_off(8.min(b.len()))
}

struct Aparelho(HANDLE);
impl Aparelho {
    /// Sem pedir leitura nem escrita: serve só para perguntar as características.
    fn abrir(nome: &str) -> Option<Self> {
        let modo = FILE_SHARE_READ | FILE_SHARE_WRITE;
        unsafe { CreateFileW(&HSTRING::from(nome), 0, modo, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None) }.ok().map(Self)
    }
    /// A resposta vem alinhada em 8 bytes, como as estruturas do Windows pedem.
    fn perguntar(&self, codigo: u32, pergunta: Option<&STORAGE_PROPERTY_QUERY>) -> Option<(Vec<u64>, usize)> {
        let mut b = vec![0u64; 512];
        let mut n = 0u32;
        unsafe {
            DeviceIoControl(
                self.0,
                codigo,
                pergunta.map(|p| p as *const _ as *const c_void),
                pergunta.map_or(0, |_| size_of::<STORAGE_PROPERTY_QUERY>() as u32),
                Some(b.as_mut_ptr() as *mut c_void),
                (b.len() * 8) as u32,
                Some(&mut n),
                None,
            )
        }
        .ok()?;
        Some((b, n as usize))
    }
    fn propriedade(&self, id: STORAGE_PROPERTY_ID) -> Option<(Vec<u64>, usize)> {
        let p = STORAGE_PROPERTY_QUERY { PropertyId: id, QueryType: PropertyStandardQuery, ..Default::default() };
        self.perguntar(IOCTL_STORAGE_QUERY_PROPERTY, Some(&p))
    }
}
impl Drop for Aparelho {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) }.ok();
    }
}

/// Lê a estrutura no começo da resposta, se ela couber.
fn ler<T: Copy>((b, n): &(Vec<u64>, usize)) -> Option<T> {
    (*n >= size_of::<T>()).then(|| unsafe { std::ptr::read(b.as_ptr() as *const T) })
}

fn discos() -> Vec<Value> {
    let mut lista: Vec<(Option<u32>, Value)> = Vec::new();
    for n in 0..32u32 {
        let Some(a) = Aparelho::abrir(&format!(r"\\.\PhysicalDrive{n}")) else { continue };
        let tamanho = a.perguntar(IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, None).and_then(|r| {
            // O fim da estrutura varia; o tamanho do disco fica no começo dela.
            (r.1 >= 32).then(|| unsafe { std::ptr::addr_of!((*(r.0.as_ptr() as *const DISK_GEOMETRY_EX)).DiskSize).read_unaligned() })
        });
        let tamanho = tamanho.unwrap_or(0).max(0);
        let resposta = a.propriedade(StorageDeviceProperty);
        let dados: Option<STORAGE_DEVICE_DESCRIPTOR> = resposta.as_ref().and_then(ler);
        let texto = |onde: u32| -> String {
            let Some((b, n)) = resposta.as_ref() else { return String::new() };
            let bytes: Vec<u8> = b.iter().flat_map(|x| x.to_ne_bytes()).take(*n).collect();
            let t = bytes.get(onde as usize..).filter(|_| onde > 0).unwrap_or_default();
            String::from_utf8_lossy(t.split(|b| *b == 0).next().unwrap_or_default()).trim().to_owned()
        };
        let modelo = dados.map_or(String::new(), |d| format!("{} {}", texto(d.VendorIdOffset), texto(d.ProductIdOffset)).trim().to_owned());
        let gira = a.propriedade(StorageDeviceSeekPenaltyProperty).as_ref().and_then(ler::<DEVICE_SEEK_PENALTY_DESCRIPTOR>);
        let tipo = match (dados.map(|d| d.BusType.0), gira.map(|g| g.IncursSeekPenalty)) {
            (Some(BARRAMENTO_USB), _) => "USB",
            (Some(BARRAMENTO_NVME), _) => "SSD NVMe",
            (_, Some(gira)) => if gira.into() { "HD" } else { "SSD" },
            _ => "",
        };
        lista.push((Some(n), json!({ "modelo": modelo, "tipo": tipo, "tamanho": tamanho, "volumes": [] })));
    }
    let letras = unsafe { GetLogicalDrives() };
    for i in 0..26u8 {
        let letra = (b'A' + i) as char;
        let raiz = HSTRING::from(format!(r"{letra}:\"));
        if letras >> i & 1 == 0 || unsafe { GetDriveTypeW(&raiz) } != DISCO_FIXO {
            continue;
        }
        let (mut total, mut livre) = (0u64, 0u64);
        if unsafe { GetDiskFreeSpaceExW(&raiz, None, Some(&mut total), Some(&mut livre)) }.is_err() {
            continue; // bloqueado pelo BitLocker ou sem formatação
        }
        let onde = Aparelho::abrir(&format!(r"\\.\{letra}:"))
            .and_then(|a| a.perguntar(IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS, None))
            .as_ref()
            .and_then(ler::<VOLUME_DISK_EXTENTS>)
            .filter(|v| v.NumberOfDiskExtents > 0)
            .map(|v| v.Extents[0].DiskNumber);
        let volume = json!({ "letra": letra.to_string(), "total": total, "livre": livre });
        let achado = lista.iter().position(|(n, _)| n.is_some() && *n == onde);
        let achado = achado.unwrap_or_else(|| {
            // Disco que o Windows monta de vários aparelhos: aparece sem modelo.
            lista.push((onde, json!({ "modelo": "", "tipo": "", "tamanho": total, "volumes": [] })));
            lista.len() - 1
        });
        if let Some(v) = lista[achado].1["volumes"].as_array_mut() {
            v.push(volume);
        }
    }
    lista.into_iter().map(|(_, d)| d).collect()
}
