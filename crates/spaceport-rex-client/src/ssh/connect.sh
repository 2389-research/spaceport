# ABOUTME: Verify a Linux Rex listener and announce the SSH login before forwarding.
# ABOUTME: Run under Bash on the remote host, with stdin reserved for the control stream.
set -euo pipefail
export LC_ALL=C PATH=/usr/bin:/bin
login=$(id -un)
uid=$(id -u)
gid=$(id -g)
socket=/run/user/$uid/rex/server.sock

# A socket alone could activate a service. Require a single running Rex owner.
verify_listener() {
    [[ -S $socket && ! -L $socket && -O $socket ]]
    [[ $(systemctl --user show rex.socket --property=ActiveState --value) == inactive ]]
    local pid
    pid=$(ss -lxnpH | awk -v s="$socket" '
        $5==s {
            n++
            if ($9 ~ /^users:\(\("rex",pid=[0-9]+,fd=[0-9]+\)\)$/) {
                split($9,a,/[=,]/)
                print a[3]
            }
        }
        END {exit n!=1}')
    [[ -n $pid && /proc/$pid/exe -ef /bin/rex ]]
}

verify_listener
pin=$(env -i PATH=/usr/bin:/bin HOME=/nonexistent REX_CONFIG=/dev/null REX_AUTOSTART=0 \
    /bin/rex --autostart=false --server "$socket" --timeout 4s whoami --json </dev/null |
    head -c "$1")
verify_listener
printf -v header '%s\n%s\n%s\n%s' "$login" "$uid" "$gid" "$pin"
printf '%08d%s' "${#header}" "$header"
exec /bin/socat STDIO UNIX-CONNECT:"$socket"
