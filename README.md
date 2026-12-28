# certmint

streamlined TLS certificate generation

![./docs/logo-monochrome.png](./docs/logo-monochrome.png)

## Examples

### generate CA cert

```shell
cargo run gen \
    --ca \
    --self-signed \
    --organization-name 'Internal Inc' \
    --common-name 'Internal' \
    --country-name 'US' \
    --locality-name 'New York' \
    --state-or-province-name 'New York' \
    --server-auth \
    ca.internal.com
```
