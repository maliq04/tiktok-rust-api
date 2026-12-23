-- ============================================================
-- Dashboard Tables Migration
-- Run once against db_tiktok_downloader
-- ============================================================

-- API Keys table
CREATE TABLE IF NOT EXISTS api_keys (
  id           BIGINT UNSIGNED  NOT NULL AUTO_INCREMENT,
  user_id      BIGINT UNSIGNED  NOT NULL,
  label        VARCHAR(100)     NOT NULL,
  key_hash     VARCHAR(64)      NOT NULL,          -- SHA-256 hex of full key
  key_prefix   VARCHAR(20)      NOT NULL,          -- e.g. "tdk_a1b2c3d4"
  is_active    TINYINT(1)       NOT NULL DEFAULT 1,
  created_at   DATETIME         NOT NULL DEFAULT CURRENT_TIMESTAMP,
  last_used_at DATETIME         NULL,
  PRIMARY KEY (id),
  UNIQUE KEY uq_key_hash (key_hash),
  INDEX idx_api_keys_user (user_id),
  CONSTRAINT fk_api_keys_user FOREIGN KEY (user_id) REFERENCES users (id) ON DELETE CASCADE
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;

-- Request logs table
CREATE TABLE IF NOT EXISTS request_logs (
  id          BIGINT UNSIGNED  NOT NULL AUTO_INCREMENT,
  user_id     BIGINT UNSIGNED  NOT NULL,
  api_key_id  BIGINT UNSIGNED  NULL,
  endpoint    VARCHAR(255)     NOT NULL,
  http_status SMALLINT UNSIGNED NOT NULL,
  duration_ms INT UNSIGNED     NOT NULL DEFAULT 0,
  summary     VARCHAR(500)     NOT NULL DEFAULT '',
  created_at  DATETIME         NOT NULL DEFAULT CURRENT_TIMESTAMP,
  PRIMARY KEY (id),
  INDEX idx_logs_user    (user_id),
  INDEX idx_logs_created (created_at),
  CONSTRAINT fk_logs_user    FOREIGN KEY (user_id)    REFERENCES users     (id)       ON DELETE CASCADE,
  CONSTRAINT fk_logs_api_key FOREIGN KEY (api_key_id) REFERENCES api_keys  (id)       ON DELETE SET NULL
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4;
