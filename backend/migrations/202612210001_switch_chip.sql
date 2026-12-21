-- no-transaction
-- Programmable switches beyond Tofino: `chip` names the switch ASIC family and
-- `version` becomes the Tofino generation only (NULL for other chips).
--
-- SQLite cannot relax the old `version IN (1, 2)` CHECK in place, so the table
-- is rebuilt with the documented 12-step procedure. Foreign keys must be off
-- while the old table is dropped: with them on, DROP TABLE would cascade into
-- tofino_ports and bookings. PRAGMA foreign_keys is a no-op inside a
-- transaction, hence `no-transaction` above and the explicit BEGIN/COMMIT.

PRAGMA foreign_keys = OFF;

BEGIN;

CREATE TABLE tofinos_new (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE,
    chip TEXT NOT NULL DEFAULT 'tofino' CHECK (chip IN ('tofino', 'x2')),
    version INTEGER CHECK (version IN (1, 2)),
    notes TEXT NOT NULL DEFAULT '',
    active INTEGER NOT NULL DEFAULT 1,
    mgmt_peer_port_id TEXT
        REFERENCES management_switch_ports(id) ON DELETE SET NULL,
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    CHECK ((chip = 'tofino') = (version IS NOT NULL))
);

INSERT INTO tofinos_new (
    id, name, chip, version, notes, active, mgmt_peer_port_id,
    created_at, updated_at
)
SELECT id, name, 'tofino', version, notes, active, mgmt_peer_port_id,
       created_at, updated_at
FROM tofinos;

DROP TABLE tofinos;
ALTER TABLE tofinos_new RENAME TO tofinos;

CREATE UNIQUE INDEX IF NOT EXISTS idx_tofinos_mgmt_peer
    ON tofinos(mgmt_peer_port_id);

COMMIT;

PRAGMA foreign_keys = ON;
