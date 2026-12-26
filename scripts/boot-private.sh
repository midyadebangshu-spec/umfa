#!/bin/sh
# Runs inside the booted image, as root (see boot-test.py --diagnose). Checks
# Settings' "Private address" with two simulated Wi-Fi radios: one is a hotspot,
# standing in for a router, and the other joins it. The network is switched on
# and off with the same nmcli settings the app uses. Lines start with PRIVATE.
exec > /dev/ttyS0 2>&1

# Kept the same as apps/umfa-settings/core/src/private.rs; a test there checks
on="802-11-wireless.cloned-mac-address stable-ssid ipv4.dhcp-send-hostname no ipv6.dhcp-send-hostname no ipv6.dhcp-duid stable-uuid"
password=umfa-test-1234

check() { what=$1; shift; if "$@"; then echo "PRIVATE PASS $what"; else echo "PRIVATE FAIL $what"; fi; }
radios() { for n in /sys/class/net/*; do [ -e "$n/phy80211" ] && echo "${n##*/}"; done | sort; }

modprobe mac80211_hwsim radios=2 || { echo "PRIVATE SKIP no simulated radios in this kernel"; exit 0; }
sleep 5
# shellcheck disable=SC2046
set -- $(radios)
[ $# -eq 2 ] || { echo "PRIVATE SKIP expected two radios, found: $*"; modprobe -r mac80211_hwsim; exit 0; }
router=$1
client=$2
real=$(cat "/sys/class/net/$client/phy80211/macaddress")
echo "PRIVATE router=$router client=$client real address $real, computer name $(hostname)"
nmcli radio wifi on

hotspot() {
    nmcli connection delete umfa-test-router >/dev/null 2>&1
    nmcli connection add type wifi ifname "$router" con-name umfa-test-router ssid "$1" autoconnect no \
        802-11-wireless.mode ap 802-11-wireless.band bg 802-11-wireless.channel 1 \
        ipv4.method shared ipv6.method disabled wifi-sec.key-mgmt wpa-psk wifi-sec.psk "$password" >/dev/null
    nmcli connection up umfa-test-router >/dev/null
    sleep 3
}
# Join for the first time, as the welcome screen does
join() {
    for _ in 1 2 3 4 5 6; do
        nmcli device wifi rescan ifname "$client" 2>/dev/null
        sleep 5
        nmcli device wifi connect "$1" password "$password" ifname "$client" name "umfa-test-$1" && break
    done
}
again() { nmcli connection down uuid "$1" >/dev/null 2>&1; sleep 2; nmcli connection up uuid "$1" ifname "$client" >/dev/null; }
uuid_of() { nmcli -g connection.uuid connection show "umfa-test-$1"; }
# The address the router is being shown; empty unless really connected
seen() {
    sleep 4
    [ "$(nmcli -g GENERAL.STATE device show "$client" | cut -d' ' -f1)" = 100 ] || return 0
    cat "/sys/class/net/$client/address"
}
# The name the router was told, from the lease it gave; "*" is no name
told() { awk -v mac="$1" 'tolower($2) == tolower(mac) { name = $4 } END { print name }' "/var/lib/NetworkManager/dnsmasq-$router.leases"; }
switch_on() { nmcli connection modify uuid "$1" $on; }
switch_off() {
    nmcli connection modify uuid "$1" 802-11-wireless.cloned-mac-address "" \
        ipv4.dhcp-send-hostname "" ipv6.dhcp-send-hostname "" ipv6.dhcp-duid ""
}
kept() { nmcli -g 802-11-wireless.cloned-mac-address connection show uuid "$1"; }

hotspot umfa-one
join umfa-one
one=$(uuid_of umfa-one)
address=$(seen)
echo "PRIVATE off: router sees $address, was told the name '$(told "$address")'"
check "off by default shows the real address" [ "$address" = "$real" ]

check "switching on is accepted" switch_on "$one"
again "$one"
first=$(seen)
echo "PRIVATE on: router sees $first, was told the name '$(told "$first")'"
check "on shows a made-up address" [ -n "$first" -a "$first" != "$real" ]
check "on keeps the computer's name from the router" [ "$(told "$first")" = "*" ]
again "$one"
check "the same address on the next visit" [ "$(seen)" = "$first" ]

hotspot umfa-two
join umfa-two
two=$(uuid_of umfa-two)
switch_on "$two"
again "$two"
second=$(seen)
echo "PRIVATE second network: router sees $second"
check "another network gets another address" [ -n "$second" -a "$second" != "$first" -a "$second" != "$real" ]

# What the app reads, on this version of NetworkManager
echo "PRIVATE as the app reads it:"
nmcli -t -f connection.uuid,802-11-wireless.mode,802-11-wireless.cloned-mac-address connection show uuid "$one" uuid "$two"

# Ubuntu saves networks through netplan: does the choice survive being read back?
systemctl restart NetworkManager
sleep 10
check "still on after a restart" [ "$(kept "$one")" = stable-ssid ]
hotspot umfa-one
again "$one"
check "the same address after a restart" [ "$(seen)" = "$first" ]
grep -h -v password /etc/netplan/*"$one"*.yaml 2>/dev/null

check "switching off is accepted" switch_off "$one"
again "$one"
address=$(seen)
echo "PRIVATE off again: router sees $address, was told the name '$(told "$address")'"
check "off again shows the real address" [ "$address" = "$real" ]

nmcli connection delete umfa-test-umfa-one umfa-test-umfa-two umfa-test-router >/dev/null 2>&1
modprobe -r mac80211_hwsim
echo "PRIVATE DONE"
exit 0
