CREATE TABLE genres(
    id uuid NOT NULL DEFAULT gen_random_uuid(),
    PRIMARY KEY (id),
    genre TEXT NOT NULL
);


