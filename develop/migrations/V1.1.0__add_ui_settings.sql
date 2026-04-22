-- V1.1.0 Add UI customization settings to user_settings table

ALTER TABLE user_settings 
ADD COLUMN theme_mode VARCHAR(20) DEFAULT 'dark' COMMENT 'UI主题模式: light 或 dark',
ADD COLUMN primary_color VARCHAR(20) DEFAULT '#1867C0' COMMENT '自定义系统主色调 (RGB Hex)';
