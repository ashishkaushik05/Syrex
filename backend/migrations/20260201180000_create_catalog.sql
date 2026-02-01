-- Create products table
CREATE TABLE products (
    id UUID PRIMARY KEY,
    name TEXT NOT NULL,
    category TEXT NOT NULL, -- Enum: ProductCategory
    description TEXT,
    base_price NUMERIC(15, 2) NOT NULL DEFAULT 0,
    tax_percentage NUMERIC(5, 2) NOT NULL DEFAULT 0,
    threshold INT NOT NULL DEFAULT 0,
    warning_percentage INT NOT NULL DEFAULT 0,
    danger_percentage INT NOT NULL DEFAULT 0,
    brand_name TEXT NOT NULL,
    dimensions TEXT,
    filled_weight NUMERIC(10, 2),
    warranty_months INT NOT NULL DEFAULT 0,
    grace_months INT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index for searching products by category
CREATE INDEX idx_products_category ON products(category);
