-- Files uploaded by the users
CREATE TABLE files (
    id                  VARCHAR(32)     NOT NULL,

    status              VARCHAR(32)     NOT NULL,
    use_sidecars        BOOLEAN         NOT NULL,

    original_filename   VARCHAR(512),
    sha256_checksum     BLOB            NOT NULL,

    path                VARCHAR(512)    NOT NULL,
    
    size_bytes          BIGINT          NOT NULL,
    duration_ms         BIGINT,

    width               INT,
    height              INT,

    mimetype            VARCHAR(128)    NOT NULL,
    mimekind            VARCHAR(32)     NOT NULL,

    PRIMARY KEY (id)
);

CREATE INDEX idx_files_sha256_checksum  ON files(sha256_checksum);
CREATE INDEX idx_files_mimekind         ON files(mimekind);

-- Derivatives of files uploaded by the user
CREATE TABLE sidecars (
    file_id             VARCHAR(32)     NOT NULL,
    kind                VARCHAR(32)     NOT NULL,

    created_at          TIMESTAMPTZ     NOT NULL,

    path                VARCHAR(512)    NOT NULL,

    size_bytes          BIGINT          NOT NULL,
    duration_ms         BIGINT,

    width               INT,
    height              INT,

    mimetype            VARCHAR(128)    NOT NULL,

    PRIMARY KEY (file_id, kind),
    FOREIGN KEY (file_id) REFERENCES files(id) ON DELETE CASCADE
);

-- Assets managed by the application
CREATE TABLE assets (
    id              BIGINT      NOT NULL,

    file_id         VARCHAR(32) NOT NULL,

    color           INT,
    thubmhash       BLOB,

    title           VARCHAR(128),
    caption         VARCHAR(512),
    source_url      VARCHAR(512),

    created_at      TIMESTAMPTZ NOT NULL,
    updated_at      TIMESTAMPTZ,
    deleted_at      TIMESTAMPTZ,

    parent_asset_id BIGINT,

    PRIMARY KEY (id),
    FOREIGN KEY (file_id)           REFERENCES files(id),
    FOREIGN KEY (parent_asset_id)   REFERENCES assets(id)  ON DELETE SET NULL,

    CONSTRAINT  valid_parent    CHECK (id <> parent_asset_id),
    CONSTRAINT  valid_dimension CHECK (
        (
            (width IS NULL) AND (height IS NULL)
        )
        OR (
            (width IS NOT NULL AND width > 0) AND (height IS NOT NULL AND height > 0)
        )
    )
);

CREATE INDEX idx_assets_file_id ON assets(file_id);
CREATE INDEX idx_assets_parent  ON assets(parent_asset_id);

-- Information about background tasks being performed for an asset
CREATE TABLE asset_jobs (
    asset_id                BIGINT      NOT NULL,

    meta_extracted_at       TIMESTAMPTZ,
    sidecars_generated_at   TIMESTAMPTZ,

    PRIMARY KEY (asset_id),
    FOREIGN KEY (asset_id)  REFERENCES assets(id) ON DELETE CASCADE
);

-- Asset uploading state. Removed after a successful upload.
CREATE TABLE asset_uploading (
    asset_id                BIGINT      NOT NULL,

    created_at              TIMESTAMPTZ NOT NULL,

    state                   VARCHAR(32) NOT NULL,
    error                   VARCHAR(64),

    PRIMARY KEY (asset_id),
    FOREIGN KEY (asset_id)  REFERENCES assets(id) ON DELETE CASCADE
);
