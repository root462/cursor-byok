-- Balance snapshots power the provider balance trend chart.
CREATE TABLE provider_balance_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    vendor_id TEXT NOT NULL,
    currency TEXT NOT NULL,
    amount REAL NOT NULL,
    recorded_at_ms INTEGER NOT NULL
);

CREATE INDEX provider_balance_history_vendor_time
    ON provider_balance_history(vendor_id, recorded_at_ms);
