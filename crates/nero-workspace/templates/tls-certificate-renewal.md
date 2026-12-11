---
id: 0193a5f0-0000-7000-8000-000000000203
title: "TLS certificate renewal"
revision: 1
variables:
  - id: DOMAIN
    label: Domain on the certificate
    required: true
  - id: HOST
    label: Server that serves it
    required: true
---

# TLS certificate renewal

For a certificate that is not renewed on its own, or when automatic renewal failed.

## Check when it expires {#expiry}

```nero
kind: shell
expected: Expiry date written down
```

```sh
echo | openssl s_client -connect {{DOMAIN}}:443 -servername {{DOMAIN}} 2>/dev/null | openssl x509 -noout -enddate
```

## Renew the certificate {#renew}

```nero
kind: shell
risk: medium
depends_on: [expiry]
expected: A new certificate and key on {{HOST}}
rollback: Put the previous certificate files back
```

```sh
ssh {{HOST}} "sudo certbot renew --cert-name {{DOMAIN}}"
```

## Reload the web server {#reload}

```nero
kind: shell
risk: medium
depends_on: [renew]
expected: Configuration test passes, reload without dropped connections
```

```sh
ssh {{HOST}} "sudo nginx -t && sudo systemctl reload nginx"
```

## Check from outside {#verify}

```nero
kind: shell
depends_on: [reload]
final: true
expected: The new expiry date, and the full chain is sent
```

```sh
echo | openssl s_client -connect {{DOMAIN}}:443 -servername {{DOMAIN}} -showcerts 2>/dev/null | openssl x509 -noout -enddate -issuer
```
