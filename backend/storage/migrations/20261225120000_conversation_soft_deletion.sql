ALTER TABLE conversations
    ADD COLUMN sender_deleted_at TIMESTAMP WITH TIME ZONE,
    ADD COLUMN receiver_deleted_at TIMESTAMP WITH TIME ZONE;
