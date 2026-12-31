# variant_api

A REST and WebSocket API for genetic variants, used in notebook 08.

- **Axum** for routing, extractors, middleware and WebSockets
- **SQLx** with SQLite for queries, a connection pool and migrations
- **Bearer tokens** with two roles: `reader-token` may read, `curator-token` may also write

| Method and path | Token | Does |
| --- | --- | --- |
| `GET /health` | none | `ok` |
| `GET /api/variants?gene=BRCA1&limit=10` | reader or curator | list variants |
| `GET /api/variants/{id}` | reader or curator | one variant |
| `POST /api/variants` | curator | create (JSON body) |
| `PATCH /api/variants/{id}` | curator | change `significance` |
| `DELETE /api/variants/{id}` | curator | delete |
| `GET /ws/gc` (WebSocket) | none | send a sequence, get its GC fraction back |

## Run it

```bash
cargo run          # creates variants.db, runs the migrations, listens on http://127.0.0.1:3000
```

In another terminal:

```bash
curl localhost:3000/health
curl -X POST localhost:3000/api/variants \
  -H 'Authorization: Bearer curator-token' -H 'Content-Type: application/json' \
  -d '{"chrom":"chr17","pos":43044295,"ref_allele":"G","alt_allele":"A","gene":"BRCA1"}'
curl -H 'Authorization: Bearer reader-token' 'localhost:3000/api/variants?gene=BRCA1'
```

## Test it

```bash
cargo test         # 7 API tests against an in-memory database, including a WebSocket test
```

The tokens are hard-coded for teaching. A real service would store hashed tokens or issue signed
JWTs, and would read secrets from the environment.
