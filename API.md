# API Documentation (handlers.rs)

This document describes the HTTP API endpoints implemented in `src/handlers.rs`. All endpoints use JSON request/response bodies unless noted.

**Base URL**
Routes are registered at the application root (no explicit prefix in `src/config.rs`).

**Content Type**
Send `Content-Type: application/json` for JSON bodies.

**Pagination**
Endpoints that accept pagination use query parameters:
- `page` (u32, default `1`, minimum `1`)
- `limit` (u32, default `100`, maximum `1000`)

Invalid or missing values fall back to defaults.

## Models

**Container**
```json
{
  "id": "string",
  "name": "string"
}
```

**Condition**
```json
{
  "field": "string",
  "operator": "string",
  "value": "string"
}
```

**Tag**
```json
{
  "id": "string",
  "container_id": "string",
  "name": "string",
  "event": "string",
  "conditions": [Condition],
  "action": "string"
}
```

**NewTag**
```json
{
  "name": "string",
  "event": "string",
  "conditions": [Condition],
  "action": "string"
}
```

**TagUpdate**
```json
{
  "name": "string | null",
  "event": "string | null",
  "conditions": "[Condition] | null",
  "action": "string | null"
}
```
All fields are optional.

**Track**
```json
{
  "id": "string",
  "container_id": "string",
  "event": "string",
  "timestamp": 0,
  "data": "string",
  "received_at": "RFC3339 timestamp"
}
```

**NewTrack**
```json
{
  "container_id": "string",
  "event": "string",
  "timestamp": 0,
  "data": "string"
}
```

**Paginated<T>**
The handlers currently return the `Paginated<T>` wrapper from the `pagination` crate. It contains the list of items plus pagination metadata. Shape depends on the serializer for `Paginated<T>`.

## Endpoints

### GET `/containers`
List containers.

Query parameters:
- `page`
- `limit`

Response:
- `200 OK`: `Paginated<Container>`
- `500 Internal Server Error`

### POST `/containers`
Create a container.

Body:
```json
{
  "name": "string (optional)"
}
```

Response:
- `201 Created`: `Container`
- `500 Internal Server Error`

### GET `/containers/{cid}`
Fetch a container by ID.

Response:
- `200 OK`: `Container`
- `404 Not Found`: `{"error": "Not found"}`
- `500 Internal Server Error`

### GET `/containers/{cid}/tags`
List tags for a container.

Query parameters:
- `page`
- `limit`

Response:
- `200 OK`: `Paginated<Tag>`
- `500 Internal Server Error`

### POST `/containers/{cid}/tags`
Create a tag for a container.

Body: `NewTag`

Response:
- `201 Created`: `Tag`
- `500 Internal Server Error`

### GET `/containers/{cid}/config`
Alias for listing tags with CORS enabled.

Query parameters:
- `page`
- `limit`

Response:
- `200 OK`: `[Tag]`
- `500 Internal Server Error`

Headers:
- `Access-Control-Allow-Origin: *`

### PUT `/tags/{tid}`
Update a tag by ID.

Body: `TagUpdate`

Response:
- `200 OK`: `Tag`
- `404 Not Found`: `{"error": "Not found"}`
- `500 Internal Server Error`

### DELETE `/tags/{tid}`
Delete a tag by ID.

Response:
- `200 OK`: `{"deleted": true}`
- `404 Not Found`: `{"error": "Not found"}`
- `500 Internal Server Error`

### POST `/track`
Create a tracking event. The event is buffered and may be persisted asynchronously.

Body: `NewTrack`

Response:
- `201 Created`: `{"ok": true}`
- `500 Internal Server Error`

Headers:
- `Access-Control-Allow-Origin: *`

### GET `/tracks`
List tracking events.

Query parameters:
- `containerId` (optional, string)
- `page`
- `limit`

Response:
- `200 OK`: `Paginated<Track>`
- `500 Internal Server Error`
