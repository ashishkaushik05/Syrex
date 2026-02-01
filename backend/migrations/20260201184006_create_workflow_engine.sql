CREATE TABLE workflow_definitions (
    id UUID PRIMARY KEY,
    key TEXT NOT NULL,
    version INT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE(key, version) -- definitions are keyed by name + version
);

CREATE TABLE workflow_states (
    id UUID PRIMARY KEY,
    workflow_definition_id UUID NOT NULL REFERENCES workflow_definitions(id),
    key TEXT NOT NULL,
    is_terminal BOOLEAN NOT NULL DEFAULT FALSE,
    UNIQUE(workflow_definition_id, key)
);

CREATE TABLE workflow_transitions (
    id UUID PRIMARY KEY,
    workflow_definition_id UUID NOT NULL REFERENCES workflow_definitions(id),
    from_state_id UUID NOT NULL REFERENCES workflow_states(id),
    to_state_id UUID NOT NULL REFERENCES workflow_states(id),
    action_key TEXT NOT NULL,
    UNIQUE(workflow_definition_id, from_state_id, action_key)
);

CREATE TABLE workflow_instances (
    id UUID PRIMARY KEY,
    workflow_definition_id UUID NOT NULL REFERENCES workflow_definitions(id),
    current_state_id UUID NOT NULL REFERENCES workflow_states(id),
    entity_type TEXT NOT NULL,
    entity_id UUID NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX idx_workflow_instances_entity ON workflow_instances(entity_type, entity_id);
CREATE INDEX idx_workflow_transitions_lookup ON workflow_transitions(workflow_definition_id, from_state_id);
