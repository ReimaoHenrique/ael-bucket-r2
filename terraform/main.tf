resource "cloudflare_r2_bucket" "this" {
  account_id    = var.account_id
  name          = var.bucket_name
  location = upper(var.location)
}

output "bucket_name" {
  value = cloudflare_r2_bucket.this.name
}

output "bucket_location" {
  value = cloudflare_r2_bucket.this.location
}

output "s3_endpoint" {
  value = "https://${var.account_id}.r2.cloudflarestorage.com"
}
