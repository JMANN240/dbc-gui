CREATE TABLE message (
    uuid TEXT NOT NULL PRIMARY KEY,
    user_id INTEGER NOT NULL,
    name TEXT NOT NULL,
    can_id INTEGER NOT NULL,
    size INTEGER NOT NULL,
    FOREIGN KEY (user_id) REFERENCES user (id) ON DELETE CASCADE
);

CREATE TABLE message_comment (
    uuid TEXT NOT NULL PRIMARY KEY,
    message_uuid TEXT NOT NULL,
    comment TEXT NOT NULL,
    FOREIGN KEY (message_uuid) REFERENCES message (uuid) ON DELETE CASCADE
);

CREATE TABLE signal (
    uuid TEXT NOT NULL PRIMARY KEY,
    message_uuid TEXT NOT NULL,
    name TEXT NOT NULL,
    value_type TEXT NOT NULL,
    byte_order TEXT NOT NULL,
    start_bit INTEGER NOT NULL,
    length INTEGER NOT NULL,
    factor REAL NOT NULL,
    offset REAL NOT NULL,
    min REAL,
    max REAL,
    unit TEXT,
    FOREIGN KEY (message_uuid) REFERENCES message (uuid) ON DELETE CASCADE
);

CREATE TABLE signal_comment (
    uuid TEXT NOT NULL PRIMARY KEY,
    signal_uuid TEXT NOT NULL,
    comment TEXT NOT NULL,
    FOREIGN KEY (signal_uuid) REFERENCES signal (uuid) ON DELETE CASCADE
);
