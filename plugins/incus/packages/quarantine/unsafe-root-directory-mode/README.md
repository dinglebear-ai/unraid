# Old packages you must not use

Do not publish or install these packages. Their folders, also the top one (`./`),
were packed so that anyone could write to them (mode `0777`). Unraid's `upgradepkg`
then gave the server's own top folder that mode, and SSH stopped accepting
new logins with a key, because its `StrictModes` check refuses such folders.

Build 54 replaces them. It leaves out the top folder, gives every
folder the mode `root:root 0755`, and makes the plugin's own helper programs
executable again.

| Build | SHA-256 |
|---|---|
| 48 | `684efa146b86707666d5191303941bfabcad7e4f10ea714f9c3fda3b0540d315` |
| 49 | `cdb39b5fcb99b4074c10c093679178253c6aa47bc8e6a56ace9380fa6bbf69d4` |
| 50 | `44546b3562f183e28b3eac166260896635cf7606561f4b2ce5667e08922bdaa6` |
| 51 | `71e69f77e8af3aa5d561bd296acdb15625525561af834f3f86b67fbd616b0c8f` |
| 52 | `08ace6310036e29e31a03e9fd02a94807e8b0adef2a5fb2e0c617a8d9345e5af` |

The release check refuses builds 48 to 52 in the `packages/` folder that is in use.
They are kept here as evidence, where neither the build script nor the plugin's download address
can pick them up.
