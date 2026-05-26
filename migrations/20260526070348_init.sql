-- Add migration script here
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE users(
    id uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
    email TEXT NOT NULL UNIQUE,
    password TEXT NOT NULL, 
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);


CREATE TABLE orders (
    id  uuid  PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id uuid NOT NULL REFERENCES users(id),
    market TEXT NOT NULL ,
    side TEXT NOT NULL,
    qty DECIMAL NOT NULL,
    filled_qty DECIMAL NOT NULL DEFAULT 0, 
    order_status TEXT NOT NULL ,
    leverage DECIMAL NOT NULL  DEFAULT 1, 
    order_type TEXT NOT NULL,
    price       DECIMAL,
    margin_used DECIMAL NOT NULL,
    reduce_only  BOOLEAN DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()   -- it is required ?  
);

CREATE TABLE markets(
    id      uuid PRIMARY KEY DEFAULT uuid_generate_v4(),
    name    TEXT NOT NULL UNIQUE,
    -- what is Foreign key relation ?
    max_leverage INT NOT NULL DEFAULT 20, 
    maintenance_margin DECIMAL NOT NULL DEFAULT 0.05,
    initial_margin DECIMAL NOT NULL DEFAULT 0.10,
    funding_interval   INT NOT NULL DEFAULT 28800,     -- 8 hours in seconds
    tick_size       DECIMAL NOT NULL,
    lot_size    DECIMAL NOT NULL,
    is_active   BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
);