create database if not exists bangumi;
use bangumi;

-- 1. Create users table
create table if not exists users (
    id int auto_increment primary key,
    username varchar(255) not null unique,
    password_hash varchar(255) not null,
    created_at datetime not null default current_timestamp,
    updated_at datetime not null default current_timestamp on update current_timestamp
);

-- 2. Create user_settings table
create table if not exists user_settings (
    user_id int primary key,
    alist_url varchar(255),
    alist_username varchar(255),
    alist_password varchar(255),
    alist_download_dir varchar(255),
    created_at datetime not null default current_timestamp,
    updated_at datetime not null default current_timestamp on update current_timestamp,
    foreign key (user_id) references users(id) on delete cascade
);

-- 3. Create bangumi table
create table if not exists bangumi (
    id int primary key auto_increment,
    name varchar(255) not null comment '动漫名称',
    description text comment '动漫简介',
    bangumi_tv_id int null comment 'bangumi.tv 动漫ID',
    tmdb_id bigint unsigned null comment 'TMDB 动漫ID',
    mikan_id int null comment 'mikan 动漫ID',
    air_date datetime null comment '播出日期',
    air_week int null comment '播出星期',
    rating float8 null comment '评分',
    created_at datetime not null default current_timestamp comment '创建时间',
    updated_at datetime not null default current_timestamp on update current_timestamp comment '更新时间',
    poster_image_url varchar(255) null comment '海报图片',
    backdrop_image_url varchar(255) null comment '背景图片',
    season_number bigint unsigned null comment '季数',
    ep_count int not null comment '总集数',
    ep_start_number int not null comment '开始集数' default 1,
    calendar_season varchar(50) null comment '放送季',
    bgm_kind enum ('anime', 'movie') null,
    unique key `uk_mikan_id` (`mikan_id`),
    unique key `uk_bangumi_tv_id` (`bangumi_tv_id`),
    key `uk_tmdb_id` (`tmdb_id`), -- Changed from unique per V1.0.4
    key `idx_calendar_season` (`calendar_season`),
    key `idx_air_date` (`air_date` desc)
) comment '用于记录番剧的信息';

-- 4. Create subscriptions table (multi-tenant)
create table if not exists subscriptions (
    user_id int not null comment '用户ID',
    bangumi_id int not null comment '番剧ID',
    subscribe_status enum('none','subscribed', 'downloaded') not null comment '状态',
    start_episode_number int null comment '开始订阅集数',
    resolution_filter varchar(255) null comment '分辨率过滤',
    language_filter varchar(255) null comment '语言过滤',
    release_group_filter varchar(255) null comment '发布组过滤',
    created_at datetime not null default current_timestamp comment '创建时间',
    updated_at datetime not null default current_timestamp on update current_timestamp comment '更新时间',
    collector_interval int null comment '种子收集间隔',
    metadata_interval int null comment '元数据刷新间隔',
    enforce_torrent_release_after_broadcast bool default true not null,
    preferred_downloader varchar(255) null,
    allow_fallback bool default true not null,
    primary key (user_id, bangumi_id),
    key `idx_subscribe_status` (`subscribe_status`),
    foreign key (user_id) references users(id) on delete cascade,
    foreign key (bangumi_id) references bangumi(id) on delete no action
) comment '订阅信息';

-- 5. Create episodes table
create table if not exists episodes (
    id int primary key auto_increment,
    bangumi_id int not null comment '番剧ID',
    number int not null comment '集数',
    sort_number int null comment '排序后的集数',
    name varchar(255) null comment '集名称',
    image_url varchar(255) null comment '图片',
    description text null comment '集简介',
    air_date date null comment '播出日期',
    duration_seconds bigint unsigned null comment '时长',
    kind enum('EP', 'SP', 'OP','ED','MAD', 'Other') not null comment '集类型' default 'EP',
    tid varchar(255) null,
    created_at datetime not null default current_timestamp comment '创建时间',
    updated_at datetime not null default current_timestamp on update current_timestamp comment '更新时间',
    unique key `uk_bangumi_id_number` (`bangumi_id`,`number`),
    foreign key (bangumi_id) references bangumi(id) on delete no action
) comment '番剧每一集的信息';

-- 6. Create torrents table
create table if not exists torrents (
    info_hash varchar(40) primary key not null comment '种子文件的info hash',
    bangumi_id int not null comment '动漫ID',
    title varchar(255) not null comment '标题',
    size bigint not null comment '文件大小',
    magnet text not null comment '磁力链接',
    data mediumblob null comment '种子文件',
    download_url varchar(255) null comment '种子下载地址',
    pub_date datetime not null comment '发布时间',
    source enum ('Mikan', 'AcgripOrg', 'NyaaLand', 'DmhyOrg', 'User') not null default 'Mikan',
    key `torrent_bangumi_id_idx` (bangumi_id),
    foreign key (bangumi_id) references bangumi(id) on delete no action
) comment '种子信息';

-- 7. Create episode_download_tasks table (multi-tenant)
create table if not exists episode_download_tasks (
    user_id int not null comment '用户ID',
    bangumi_id int not null comment '动漫ID',
    episode_number int not null comment '集数',
    state enum('missing','ready', 'downloading', 'downloaded', 'failed', 'retrying') not null comment '任务状态',
    ref_torrent_info_hash varchar(40) null comment '引用下载种子',
    created_at datetime not null default current_timestamp comment '创建时间',
    updated_at datetime not null default current_timestamp on update current_timestamp comment '更新时间',
    primary key (user_id, bangumi_id, episode_number),
    key status_idx (state),
    key ref_torrent_info_hash_idx (ref_torrent_info_hash),
    foreign key (user_id) references users(id) on delete cascade,
    foreign key (bangumi_id) references bangumi(id) on delete no action,
    foreign key (ref_torrent_info_hash) references torrents(info_hash) on delete no action
) comment '集下载状态';

-- 8. Create torrent_download_tasks table (multi-tenant)
create table if not exists torrent_download_tasks (
    user_id int not null comment '用户ID',
    info_hash varchar(40) not null comment '种子文件的info hash',
    download_status enum ('pending', 'downloading', 'completed', 'failed', 'retrying', 'cancelled', 'paused') not null,
    downloader varchar(255) not null comment '下载器名称',
    dir varchar(255) not null comment '下载目录',
    context text comment '下载器上下文',
    err_msg text null comment '错误信息',
    retry_count int not null default 0 comment '重试次数',
    next_retry_at datetime not null comment '重试时间',
    resource_type enum ('torrent', 'torrent_url', 'magnet', 'info_hash') default 'info_hash' not null,
    magnet text null,
    torrent_url text null,
    allow_fallback bool default true not null,
    tid varchar(255) null,
    created_at datetime not null default current_timestamp comment '创建时间',
    updated_at datetime not null default current_timestamp on update current_timestamp comment '更新时间',
    primary key (user_id, info_hash),
    key status_idx (download_status, updated_at desc),
    foreign key (user_id) references users(id) on delete cascade
) comment '种子下载任务';

-- 9. Create file_name_parse_record table
create table if not exists file_name_parse_record (
    file_name varchar(255) not null primary key comment '文件名称',
    release_group varchar(255) null,
    bangumi_name varchar(255) comment '动漫名称',
    season_number int null default 0 comment '季数',
    episode_number int null default 0 comment '集数',
    language varchar(255) null comment '语言',
    video_resolution varchar(255) null comment '分辨率',
    year int null,
    parser_name varchar(255) not null comment '解析器名称',
    parser_status enum('pending', 'completed', 'failed') not null comment '状态',
    err_msg text null comment '错误信息',
    created_at datetime not null default current_timestamp comment '创建时间',
    updated_at datetime not null default current_timestamp on update current_timestamp comment '更新时间',
    key `idx_parser_status` (`parser_status`)
) comment '文件名解析记录';

-- 10. Create dictionary table
create table if not exists dictionary (
    code varchar(50) not null primary key comment '字典代码',
    group_code varchar(50) not null,
    value varchar(100) not null comment '值',
    sort_order integer default 0,
    description text null
);