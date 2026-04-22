-- V1.3.0 Add multi-tenant configuration fields for Telegram, AI Parsers and 115 Cookies
ALTER TABLE user_settings 
ADD COLUMN telegram_token VARCHAR(255) DEFAULT NULL COMMENT '用户私有电报机器人 Token',
ADD COLUMN telegram_chat_id VARCHAR(100) DEFAULT NULL COMMENT '用户私有电报会话 ID',
ADD COLUMN llm_parser_type VARCHAR(50) DEFAULT 'raw' COMMENT 'AI解析器类型: raw, siliconflow, deepseek, deepbricks',
ADD COLUMN llm_api_key VARCHAR(255) DEFAULT NULL COMMENT '用户私有 AI API Key',
ADD COLUMN llm_model VARCHAR(100) DEFAULT NULL COMMENT '用户自定义 AI 模型名称',
ADD COLUMN llm_base_url VARCHAR(255) DEFAULT NULL COMMENT '用户自定义 AI 代理地址',
ADD COLUMN pan115_cookies TEXT DEFAULT NULL COMMENT '用户私有 115 网盘 Cookies';
