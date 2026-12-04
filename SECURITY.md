# Security policy

Pre-release development only. No clinical deployment and no real patient data, credentials, private keys or production tokens in this repository or CI. Report vulnerabilities privately to the project maintainers. A public disclosure contact and supported release policy are pending.

v0.1.3 stores only local endpoints and UI preferences in a user-local JSON file, validates host syntax, and uses temporary-file replacement. No connections, authentication, clinical functionality or central configuration enforcement are implemented. Release builds no longer open a separate console; persistent startup diagnostics remain pending. The executable is unsigned and for controlled test use only. Dependency lockfile, vulnerability/licence checks, supply-chain pinning and signing remain release prerequisites.

Before clinical use: authenticated and authorized connections, verified TLS, secure workstation enrollment, threat model, dependency and licence review, audit logging, privacy assessment and applicable regulatory validation. A hostname is not an authentication credential. Operating mode is not regulatory approval.
