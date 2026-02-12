-- Fix Asset Condition Enum
-- The previous migration added a constraint that requires 'scrapped' condition,
-- but the existing chk_asset_condition constraint did not include 'scrapped'.
-- This migration updates the valid values for asset condition.

ALTER TABLE assets DROP CONSTRAINT chk_asset_condition;

ALTER TABLE assets ADD CONSTRAINT chk_asset_condition CHECK (condition IN (
    'new', 'used', 'refurbished', 'damaged', 'repaired', 'scrapped'
));
