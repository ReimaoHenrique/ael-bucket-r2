variable "cloudflare_api_token" {
  description = "Token de API da Cloudflare com permissão para R2"
  type        = string
  sensitive   = true
}

variable "account_id" {
  description = "ID da conta da Cloudflare"
  type        = string
}

variable "bucket_name" {
  description = "Nome do bucket R2"
  type        = string
  default     = "meu-bucket-r2"
}

variable "location" {
  description = "Localizacao do bucket (ex: enact, weur, wnam, apac)"
  type        = string
  default     = "wnam"
}
