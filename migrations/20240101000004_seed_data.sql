-- Seed data for testing
-- Insert default rooms
INSERT INTO rooms (id, name, created_at) VALUES
    ('00000000-0000-0000-0000-000000000001', 'general', NOW()),
    ('00000000-0000-0000-0000-000000000002', 'random', NOW()),
    ('00000000-0000-0000-0000-000000000003', 'tech', NOW())
ON CONFLICT (id) DO NOTHING;
