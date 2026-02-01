-- Create assets table
CREATE TABLE assets (
    id UUID PRIMARY KEY,
    product_id UUID NOT NULL REFERENCES products(id),
    serial_number TEXT NOT NULL UNIQUE,
    status TEXT NOT NULL, -- Enum: AssetStatus
    condition TEXT NOT NULL, -- Enum: AssetCondition
    current_outlet_id UUID, -- Nullable, will reference outlets table later (or just pure ID for now)
    manufactured_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Create inventory_ledger table (Immutable History)
CREATE TABLE inventory_ledger (
    id UUID PRIMARY KEY,
    asset_id UUID NOT NULL REFERENCES assets(id),
    movement_type TEXT NOT NULL, -- Enum: InventoryMovementType
    from_outlet_id UUID,
    to_outlet_id UUID,
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_assets_product_id ON assets(product_id);
CREATE INDEX idx_assets_status ON assets(status);
CREATE INDEX idx_assets_serial_number ON assets(serial_number);
CREATE INDEX idx_ledger_asset_id ON inventory_ledger(asset_id);
