# Shared Incus runtime provider

The provider owns the host-side lease registry, not guests. Labby and Incus can
share a qualified managed runtime; an existing Incus plugin is reusable only
with explicit external opt-in. The existing plugin is never automatically
adopted, migrated, overwritten, stopped or removed by Labby's external lease.
Do not mount the Incus admin socket in a guest.

## Current implementation and limitation

- Package the lease command at /usr/local/incus-runtime/bin/lease. It serializes
  acquire, release, status and uninstall checks with /var/run/incus-runtime.lock.
  Leases survive reboots in /boot/config/plugins/incus-runtime/leases.
- Existing Incus plugin removal holds the same lock for its entire uninstall
  and refuses a dependent Labby lease. The classic installer can reload after
  RAM boot under an external Labby lease only if the verified installed
  package identity, exact cached archive SHA-256, and embedded build ID were
  recorded at external acquire, and all runtime destinations/package records
  are absent. It never permits a different package or an in-place update
  under that lease. If API activation fails on the allowed boot reinstall, it
  preserves the exact leased runtime rather than rolling back to an older
  package. A stopped preserved Labby instance still
  needs Incus, so lease release refuses while that exact instance exists or its
  absence cannot be verified. External mode never calls stop or removepkg.
- The managed package contract verifies a release manifest, exact artifact
  name/digest, and records ownership before installing. Existing runtime paths
  or configuration prevent implicit adoption. The last managed consumer may
  remove its own package only after the daemon reports zero instances; another
  lease prevents removal. Managed lifecycle is covered with a fake package
  manager, not a qualified native artifact.
- **There is no qualified clean-install runtime artifact yet.** Managed acquire
  fails unless a separate release ships the trusted runtime manifest and
  verified package. The old mixed Incus archive must not be repacked or relabeled.

## Host command contract

| Command | Semantics |
|---|---|
| lease acquire labby --external | Explicitly opt in to the existing local Incus plugin. Verify version, socket, initialized pool and configured managed ACL bridge. |
| lease acquire labby / lease acquire incus | Managed mode only; requires qualified standalone artifact. |
| lease status labby | Verify current runtime and retained lease. |
| lease release labby | Refuse if project labby-gateway still contains the instance labby-gateway, even stopped. |
| lease release incus | Release only that consumer; preserve the runtime required by any other lease. |
| lease restore | On RAM reboot, reload a verified cached managed package for retained leases only when all runtime destinations are absent. Do not start the daemon. External/no managed state is a no-op. |

Acquire/status emit JSON containing owner, mode, version, client, incus_dir,
socket, storage_pool, network. External classic leases additionally contain
classic_package, classic_sha256 and classic_build_id when verified classic
package identity is available. Repeated acquires retain this original identity.
Return codes: 0 success, 1 unavailable/unsafe/
busy/runtime failure, 2 invalid invocation. Use the returned client with a
private client configuration and local Unix remote. The Labby backend must
create its own unprivileged project/profile and must not modify the default
profile or unrelated guests. The provider validates the configured pool/bridge
and attached ACL, not the correctness of operator-authored firewall rules.

## Dedicated managed storage

A clean managed install prefers a mounted physical cache pool at /mnt/cache,
then a mounted array data disk /mnt/diskN. A named physical pool may be selected
explicitly in the managed configuration. State, dir pool and unused workspace
directories live beneath a hidden top-level .incus-runtime directory on that
physical mount, not /mnt/user/appdata or any other shared directory.

The provider refuses user-share mounts, symbolic links, unowned existing
directories, mismatched ownership markers and physical mount parents that are
not already searchable by the container's mapped root. Only the newly created
provider-owned hidden directory and its state/pool ancestors get search-only
0711 mode; workspace and ownership metadata remain private. It never changes
the mount parent or another share's permissions or ACLs. Existing state is
not silently relocated or adopted. The standalone candidate uses dir storage.

The provider starts only the Incus daemon and lxcfs child processes with the
upstream default 0022 umask, so Incus-created traversal directories retain
the modes requested by Incus itself. The enclosing provider process keeps
0077 for lease, configuration and ownership metadata. The provider does not
repair arbitrary existing directory permissions.

Although a hidden physical directory may be visible locally through shfs,
it must not be exported over SMB or NFS. The read-only export guard inspects
effective Samba and NFS export paths and configured NFS exports, rejects an
explicit registration of the hidden share, and refuses an export covering
the physical path or either shfs alias, including their parents and
descendants. Managed preparation, start, acquire and status recheck this
constraint. No share configuration is changed. Do not manually export a
covering path while the runtime is active; release remains available to
stop a managed runtime if an operator later changes export settings.


## Pinned clean-runtime path (investigated, not yet complete)

The [official 7.0.0 release](https://github.com/lxc/incus/releases/tag/v7.0.0)
ships a static Linux client and agent but no Linux daemon binary. Its source
archive (SHA-256 e6c58bac8e28b5b621043af6bf92b70446ea5a204028dd48c744482cab95b8f1)
bundles Go dependencies, libraft and libcowsql, and building the daemon also
requires native liblxc and other libraries. See the [installation documentation](https://github.com/lxc/incus/blob/v7.0.0/doc/installing.md).

Zabbly's upstream-supported LTS 7.0 repository has private-prefix Debian 13
packages. On 2027-01-01, the exact 7.0.2 amd64 incus-base and incus-client
packages were verified against the Zabbly-signed index using the published key
fingerprint. Exact input locks and signed index evidence are included. Both
packages were independently downloaded and verified. The base package includes
/opt/incus/bin/incusd, private liblxc, lxcfs and its module; the client package
contains /opt/incus/bin/incus. ELF examination found 27 files, 43 distinct
direct dependencies, and required GLIBC versions no higher than 2.38.
26 libraries were not present in the two packages or the stock-Unraid allowlist:

    libapparmor.so.1 libcap-ng.so.0 libcrypto.so.3 libelf.so.1 libepoxy.so.0
    libfuse3.so.4 libgbm.so.1 libglib-2.0.so.0 libgmp.so.10 libgnutls.so.30
    libgobject-2.0.so.0 libgpgme.so.11 libjson-glib-1.0.so.0 libnet.so.1
    libnl-3.so.200 libnuma.so.1 libpam.so.0 libpixman-1.so.0 libprotobuf-c.so.1
    libselinux.so.1 libssl.so.3 libtasn1.so.6 libtirpc.so.3 libuuid.so.1
    libuv.so.1 libvirglrenderer.so.1

A pinned Debian 13 amd64 OCI image and signed immutable Debian snapshot dated
20270101T000000Z were subsequently used to resolve and independently hash
169 Debian package inputs (including base-image libraries and license sources).
The dependency-inputs.lock.json records those exact hashes and snapshot paths.
The build selects only the private upstream /opt/incus payload, native utility
binaries and recursively needed private libraries, retains package copyright
notices and reuses the checked initialization scripts under provider-owned
paths. The candidate's ELF scan resolves all dependencies outside the host
glibc family/dynamic loader, and requires GLIBC 2.39 or newer. An isolated,
read-only, network-disabled Debian sandbox passed Incus CLI/daemon, lxcfs,
nftables, dnsmasq, rsync and ip binary-version checks and an actual one-file
squashfs creation/extraction roundtrip.

The scripts provide reproducible source acquisition and candidate packaging:

- scripts/fetch-pinned-candidates.sh: verifies the preserved Zabbly signed index,
  exact package hashes and paths, and downloads the primary packages to an
  empty directory. Does not install them.
- scripts/fetch-dependency-candidates.py: downloads the signed-index dependency
  lock's exact packages from the pinned Debian snapshots, verifying SHA-256
  and size for each.
- scripts/build-runtime-candidate.py: takes a directory containing the locked
  package files and an output directory. Produces an x86_64 standalone
  candidate archive and a candidate-manifest.json with all lock digests and
  computed minimum GLIBC. Never qualifies an artifact for installation.

**Native Unraid qualification remains mandatory:** verify the package on a
disposable stock Unraid host with cgroup v2 and mounted array, no preexisting
Incus runtime, and isolated guest network. Exercise daemon/lxcfs startup, guest
network/ACL configuration and Ubuntu guest launch, two consumer leases,
reboot restore, array shutdown and clean removal. The standalone service
uses exact process identity and does not issue broad termination commands.
The candidate includes this lifecycle, but its full daemon/guest behavior has
not been tested on an actual Unraid kernel. It does not claim all optional
classic plugin image-builder/VM dependencies are supported.

A future qualified release must ship a root-owned share/runtime-manifest.json
with the exact candidate's output fields, source-lock digests and confirmed
architecture/host ABI. Only qualification can change qualification from
candidate to verified. A copied fixture manifest is not a production
attestation. The release provider validates the package hash, minimum host
glibc, cached package identity, and preserves pending ownership on install or
restore failure. No release manifest is shipped by the candidate builder.

## Tests

Run bash tests/storage-fixtures.sh, bash tests/export-fixtures.sh,
bash tests/daemon-umask-fixtures.sh and bash tests/lease-fixtures.sh on Linux
as an unprivileged user. The daemon fixture uses the actual launch expressions
with fake executables, verifies child umask 0022 and closed inherited locks,
and verifies the enclosing umask is unchanged. Export fixtures cover absent
and unrelated exports, covering physical/shfs paths, dynamic paths, symlink
aliases and explicit share registration. Storage fixtures exercise actual provider path preparation,
rejecting user shares, symbolic links, non-searchable mounts, unowned directories
and missing owned children while checking parent permissions stay unchanged. It verifies
external classic package provenance and repeated acquire consistency, managed
RAM boot restore, two consumers and inherited registry FD closure. Run
python3 tests/test-classic-reboot-guard.py to exercise the actual XML install
guard against isolated filesystem fixtures. These tests
use temporary paths with fake Incus, package installation/removal and service
commands. No real daemon, host package manager or guest is touched.
