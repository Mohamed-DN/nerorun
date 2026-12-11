---
id: 0193a5f0-0000-7000-8000-00000000107d
title: Terraform change applied
revision: 1
variables:
  - id: WORKSPACE
    label: Terraform workspace
    required: true
---

# Terraform change applied

Applies an infrastructure change from a reviewed plan, never an apply that plans again by itself.

## Plan {#plan}

```nero
kind: shell
expected: "Saved plan; additions, changes and destroys counted"
fields:
  - id: destroys
    label: Resources destroyed
    kind: number
    required: true
```

```sh
terraform workspace select {{WORKSPACE}} && terraform plan -out=change.tfplan
```

## Review {#review}

```nero
kind: gate
depends_on: [plan]
expected: A second person reviewed the plan, especially every destroy and replace
```

## Apply the saved plan {#apply}

```nero
kind: shell
risk: high
depends_on: [review]
expected: Apply finished
rollback: "Apply the previous commit's configuration"
```

```sh
terraform apply change.tfplan
```

## No drift left {#drift}

```nero
kind: shell
depends_on: [apply]
expected: A new plan shows no changes
final: true
```

```sh
terraform plan -detailed-exitcode
```
