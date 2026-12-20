UPDATE torrents SET container = UPPER(container) WHERE container <> UPPER(container);

ALTER TABLE torrents ADD CONSTRAINT torrents_container_uppercase CHECK (container = UPPER(container));
