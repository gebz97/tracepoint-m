database:
  host: @@DB_HOST@@
  port: @@DB_PORT@@
  name: @@DB_NAME@@
  user: @@DB_USER@@
  password: @@TPM_DB_PASSWORD@@
  pool:
    max_connections: @@DB_MAX_CONN@@
    min_connections: @@DB_MIN_CONN@@
    idle_timeout: @@DB_IDLE_TIMEOUT@@

server:
  listen: @@SERVER_LISTEN@@

content_store:
  path: @@DATA_DIR@@/server/cas
  max_blob_size: 4GiB

ssh:
  key_path: @@CONFIG_DIR@@/ssh/tpm_ed25519
  pool_size: @@SSH_POOL_SIZE@@
  timeout: @@SSH_TIMEOUT@@

openbao:
  address: @@BAO_ADDRESS@@
  token: @@BAO_UNSEAL_TOKEN@@

hosts:
  fact_refresh_interval: @@HOSTS_FACT_INTERVAL@@
  unreachable_threshold: @@HOSTS_UNREACHABLE_THRESHOLD@@

tasks:
  fast_workers: @@TASKS_FAST_WORKERS@@
  slow_workers: @@TASKS_SLOW_WORKERS@@
  default_timeout: @@TASKS_DEFAULT_TIMEOUT@@

errata:
  sources:
    - type: redhat-oval
      url: https://security.access.redhat.com/data/oval/v2/
      interval: 6h
    - type: ubuntu-usn
      url: https://ubuntu.com/security/notices
      interval: 6h

webhook:
  url: ""
  secret: @@WEBHOOK_SECRET@@
