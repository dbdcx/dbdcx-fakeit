<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="misc/logo/banner-dark-theme.svg">
    <img src="misc/logo/banner-light-theme.svg" alt="dbdcx" width="180">
  </picture>
</p>
<p align="center"><strong>Fake Data</strong></p>

---

A [dbdcx](https://github.com/dbdcx/dbdc-extension-sdk) extension that generates fake data for tests, a port of the
DuckDB extension fakeit: 100 scalar functions such as `fakeit_name_full()` and `fakeit_contact_email()`.
[More](docs/fakeit.md).

```sh
bazel build -c opt //:fakeit   # bazel-bin/fakeit.wasm
bazel test //...
```

`dbdcx.yaml` declares the extension. A tag `v<version>` publishes a signed release, with the workflow of the SDK.
