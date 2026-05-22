-- Seeding script for Project Cerberus local databases

-- Insert Free tier API Key (10 requests per minute)
INSERT INTO api_keys (api_key, tier, rate_limit_per_min)
VALUES ('free_key_123', 'Free', 10)
ON CONFLICT (api_key) DO UPDATE
SET tier = 'Free', rate_limit_per_min = 10;

-- Insert Pro tier API Key (120 requests per minute)
INSERT INTO api_keys (api_key, tier, rate_limit_per_min)
VALUES ('pro_key_456', 'Pro', 120)
ON CONFLICT (api_key) DO UPDATE
SET tier = 'Pro', rate_limit_per_min = 120;

-- Insert Enterprise tier API Key (1000 requests per minute)
INSERT INTO api_keys (api_key, tier, rate_limit_per_min)
VALUES ('enterprise_key_789', 'Enterprise', 1000)
ON CONFLICT (api_key) DO UPDATE
SET tier = 'Enterprise', rate_limit_per_min = 1000;
