-- 为 bangumi 表增加发现系统所需的元数据字段
ALTER TABLE bangumi ADD COLUMN genres TEXT;
ALTER TABLE bangumi ADD COLUMN keywords TEXT;
ALTER TABLE bangumi ADD COLUMN original_name VARCHAR(255);
ALTER TABLE bangumi ADD COLUMN tagline TEXT;
ALTER TABLE bangumi ADD COLUMN studio TEXT;
ALTER TABLE bangumi ADD COLUMN status VARCHAR(255);
ALTER TABLE bangumi ADD COLUMN popularity DOUBLE;
ALTER TABLE bangumi ADD COLUMN cast TEXT;
