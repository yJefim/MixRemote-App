#!/bin/bash
# Cria a rede e a máquina gratuita do portal na Oracle Cloud. Executar no Cloud Shell. Pode repetir sem duplicar.
set -euo pipefail
C=$OCI_TENANCY
N=mixremote
FORMA=VM.Standard.E2.1.Micro # Always Free
um() { python3 -c 'import json,sys
t=sys.stdin.read().strip()
d=json.loads(t)["data"] if t else []
d=[x for x in d if x.get("lifecycle-state") not in ("TERMINATED","TERMINATING")]
print(d[0]["id"] if d else "")'; }

[ -f ~/.ssh/$N ] || { mkdir -p ~/.ssh; ssh-keygen -q -t rsa -b 3072 -N "" -C $N -f ~/.ssh/$N; }

V=$(oci network vcn list -c "$C" --display-name $N | um)
if [ -z "$V" ]; then
  echo "== Rede"
  V=$(oci network vcn create -c "$C" --display-name $N --cidr-blocks '["10.20.0.0/16"]' --dns-label $N --wait-for-state AVAILABLE --query data.id --raw-output 2>/dev/null)
fi
G=$(oci network internet-gateway list -c "$C" --vcn-id "$V" | um)
[ -n "$G" ] || G=$(oci network internet-gateway create -c "$C" --vcn-id "$V" --is-enabled true --display-name $N --wait-for-state AVAILABLE --query data.id --raw-output 2>/dev/null)
R=$(oci network vcn get --vcn-id "$V" --query 'data."default-route-table-id"' --raw-output)
L=$(oci network vcn get --vcn-id "$V" --query 'data."default-security-list-id"' --raw-output)
oci network route-table update --rt-id "$R" --force --route-rules "[{\"cidrBlock\":\"0.0.0.0/0\",\"networkEntityId\":\"$G\"}]" >/dev/null
tcp() { echo "{\"source\":\"0.0.0.0/0\",\"protocol\":\"6\",\"tcpOptions\":{\"destinationPortRange\":{\"min\":$1,\"max\":$1}}}"; }
oci network security-list update --security-list-id "$L" --force \
  --egress-security-rules '[{"destination":"0.0.0.0/0","protocol":"all"}]' \
  --ingress-security-rules "[$(tcp 22),$(tcp 80),$(tcp 443),{\"source\":\"0.0.0.0/0\",\"protocol\":\"17\",\"udpOptions\":{\"destinationPortRange\":{\"min\":3478,\"max\":3478}}},{\"source\":\"0.0.0.0/0\",\"protocol\":\"1\",\"icmpOptions\":{\"type\":3,\"code\":4}}]" >/dev/null
S=$(oci network subnet list -c "$C" --vcn-id "$V" | um)
[ -n "$S" ] || S=$(oci network subnet create -c "$C" --vcn-id "$V" --display-name $N --cidr-block 10.20.1.0/24 --dns-label portal --wait-for-state AVAILABLE --query data.id --raw-output 2>/dev/null)

I=$(oci compute instance list -c "$C" --display-name $N | um)
if [ -z "$I" ]; then
  echo "== Máquina $FORMA"
  IMG=$(oci compute image list -c "$C" --operating-system 'Canonical Ubuntu' --operating-system-version 24.04 --shape $FORMA --sort-by TIMECREATED --sort-order DESC --query 'data[0].id' --raw-output)
  for A in $(oci iam availability-domain list --query 'join(`\n`, data[].name)' --raw-output); do
    I=$(oci compute instance launch -c "$C" --availability-domain "$A" --display-name $N --shape $FORMA --image-id "$IMG" \
      --subnet-id "$S" --assign-public-ip true --ssh-authorized-keys-file ~/.ssh/$N.pub --wait-for-state RUNNING --query data.id --raw-output 2>/tmp/erro) && break
    tail -5 /tmp/erro
  done
fi
[ -n "$I" ] || { echo "FALHOU: a máquina não foi criada."; exit 1; }
IP=$(oci compute instance list-vnics --instance-id "$I" --query 'data[0]."public-ip"' --raw-output)
echo "$IP" > ~/mixremote.ip
echo "== Pronto. Forma: $(oci compute instance get --instance-id "$I" --query data.shape --raw-output)  IP: $IP"
