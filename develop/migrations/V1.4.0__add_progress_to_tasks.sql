-- Add progress column to torrent_download_tasks table
ALTER TABLE torrent_download_tasks ADD COLUMN progress DOUBLE NOT NULL DEFAULT 0.0;
