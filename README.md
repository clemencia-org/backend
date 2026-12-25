# Clemencia frontend

Welcome to the backend repository of **Clemencia**.

## Getting started

### 1) Setup

To initialize the database, you must have a `.env` file containing:
```bash
DATABASE_URL  # The URL of your database
JWT_SECRET    # The secret used to hash user auth tokens
STORAGE_ROOT  # The root directory of where all of the audio and images of
              # course items will go.
```

The `DATABASE_URL` must be provided in this format:
```
postgres://username:password@localhost:port/database
```

You can create a database using `psql`. Create a user and a database:
```bash
psql -c "CREATE USER username WITH PASSWORD 'password';" # Create user
psql -c "CREATE DATABASE database OWNER username;"       # Create database
```

### 2) Initializing the database

After creating the database and setting up your environment variables, run the
migrations to create the tables in the database:
```bash
set -a
source .env
set +a

sea-orm-cli migrate up
```

### 3) Running the server

When you run the server, you may provide an Address and a Port number to the
program, or you can omit them:

```
cargo run -- 0.0.0.0 8080
```
