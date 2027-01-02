# lab-auth

The sign-in part of `unraid-rmcp`: OAuth 2.0 and JWT, frozen as it was so that `unraid-rmcp` keeps working.

It is a copy of commit `87cec3241f9baef22335de9cc8629ebbcd8ba047` of the former Lab repository. It is a small crate of its own so that `unraid-rmcp` can go on crates.io, which doesn't accept crates that depend on a Git checkout.

Don't add features here. New work goes into `labby-auth`. This crate stays until `unraid-rmcp` has moved to that one and has been checked.

## License

MIT.
