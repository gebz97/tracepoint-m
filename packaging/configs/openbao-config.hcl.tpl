storage "postgresql" {
  connection = "host=@@DB_HOST@@ port=@@DB_PORT@@ user=openbao dbname=openbao password=@@BAO_DB_PASSWORD@@ sslmode=disable"
}

listener "tcp" {
  address     = "127.0.0.1:8200"
  tls_disable = 1
}

api_addr = "@@BAO_ADDRESS@@"
