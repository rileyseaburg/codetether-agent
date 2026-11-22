# All current mounts observed on vault.spotlessbinco.com.
# KV data remains create/read/update; system and identity access is read-only.
# Newly enabled mounts require explicit review and additional path rules.
# Cubbyhole remains isolated to the requesting token by Vault itself.
path "cubbyhole/*" {
  capabilities = ["create", "read", "update", "list"]
}
path "identity/*" {
  capabilities = ["read", "list"]
}
# No sudo or administrative writes. Sudo-protected endpoints remain restricted.
# Read access includes policy definitions and mount/auth configuration metadata.
path "sys/*" {
  capabilities = ["read", "list"]
}
path "secret/data/*" {
  capabilities = ["create", "read", "update"]
}
path "secret/metadata" {
  capabilities = ["read", "list"]
}
path "secret/metadata/*" {
  capabilities = ["read", "list"]
}
path "kv/data/*" {
  capabilities = ["create", "read", "update"]
}
path "kv/metadata" {
  capabilities = ["read", "list"]
}
path "kv/metadata/*" {
  capabilities = ["read", "list"]
}
path "humanoid-platform/data/*" {
  capabilities = ["create", "read", "update"]
}
path "humanoid-platform/metadata" {
  capabilities = ["read", "list"]
}
path "humanoid-platform/metadata/*" {
  capabilities = ["read", "list"]
}
path "micro1/data/*" {
  capabilities = ["create", "read", "update"]
}
path "micro1/metadata" {
  capabilities = ["read", "list"]
}
path "micro1/metadata/*" {
  capabilities = ["read", "list"]
}
path "quantum-forge/kv/data/*" {
  capabilities = ["create", "read", "update"]
}
path "quantum-forge/kv/metadata" {
  capabilities = ["read", "list"]
}
path "quantum-forge/kv/metadata/*" {
  capabilities = ["read", "list"]
}
path "auth/token/lookup-self" { capabilities = ["read"] }
path "auth/token/renew-self" { capabilities = ["update"] }