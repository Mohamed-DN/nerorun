---
id: 0193a5f0-0000-7000-8000-00000000101d
title: Oracle TCPS certificate renewal
revision: 1
variables:
  - id: DB_HOST
    label: Database server
    required: true
  - id: WALLET
    label: Wallet directory
    required: true
---

# Oracle TCPS certificate renewal

The listener and clients use TLS with certificates in an Oracle wallet. Renew before the expiry date
and test a client before the old certificate is removed.

## Expiry date {#expiry}

```nero
kind: shell
expected: Expiry date of the current certificate written down
```

```sh
ssh {{DB_HOST}} "orapki wallet display -wallet {{WALLET}} -complete | grep -i -A2 'Subject\|Valid'"
```

## New certificate {#request}

```nero
kind: shell
depends_on: [expiry]
expected: A request made, signed by the CA, the chain available
```

```sh
orapki wallet add -wallet {{WALLET}} -dn "CN=db.example.test" -keysize 2048 -pwd "&pw"
orapki wallet export -wallet {{WALLET}} -dn "CN=db.example.test" -request /tmp/db.csr -pwd "&pw"
```

## Import it {#import}

```nero
kind: shell
risk: medium
depends_on: [request]
expected: Root, intermediate and user certificate in the wallet
```

```sh
orapki wallet add -wallet {{WALLET}} -trusted_cert -cert ca.pem -pwd "&pw"
orapki wallet add -wallet {{WALLET}} -user_cert -cert db.pem -pwd "&pw"
```

## Reload the listener {#reload}

```nero
kind: shell
risk: medium
depends_on: [import]
expected: "Listener reloaded; TCPS endpoint answers"
```

```sh
ssh {{DB_HOST}} "lsnrctl reload"
```

## Test a client {#client}

```nero
kind: shell
depends_on: [reload]
expected: A client connects over TCPS and sees the new certificate
final: true
```

```sh
sqlplus -L app_user@"(DESCRIPTION=(ADDRESS=(PROTOCOL=TCPS)(HOST={{DB_HOST}})(PORT=2484))(CONNECT_DATA=(SERVICE_NAME=app)))"
```
