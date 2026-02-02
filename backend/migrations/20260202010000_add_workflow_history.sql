CREATE TABLE workflow_instance_history (
    id UUID PRIMARY KEY,
    workflow_instance_id UUID NOT NULL REFERENCES workflow_instances(id),
    from_state_id UUID NOT NULL REFERENCES workflow_states(id),
    to_state_id UUID NOT NULL REFERENCES workflow_states(id),
    action_key TEXT NOT NULL,
    actor_id UUID REFERENCES users(id), -- Nullable if system action
    notes TEXT, -- Optional functionality for later
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_workflow_history_instance ON workflow_instance_history(workflow_instance_id);
