# API endpoints

This document lists every endpoint accepted by the backend, its required
headers, path and body parameters, responses, and concrete JSON examples.

For shared data types, see [the types doc](./types.md)

## Conventions

- **Authentication**: Protected routes expect `Authorization: Bearer <token>`.
  Access tokens are issued by `/api/auth/login`, `/api/auth/register`, and
  `/api/auth/refresh`.
- **Cookies**: Refresh token endpoints rely on an `HttpOnly` refresh token
  cookie set by the server.

## Failure

Whenever a request fails, the server responds with a JSON as follows:

| Field | Type | Description |
| :---: | :---: | :--- |
| `message` | `string` | The error message and http response string. |
| `code` | `number` | The error code associated with the error message. |

Example:

```json
{
    "message": "409 Conflict: Username already exists",
    "code": 7
}
```

For a list of error codes, see [the error codes doc](./error-codes.md).

## Summary

| Method | Path | Auth | Request body | Success response |
| :---: | :---: | :---: | :---: | :--- |
| `POST` | `/api/auth/register` | None | JSON | A JSON of `token`, `user`, as well as a cookie. |
| `POST` | `/api/auth/login` | None | JSON | A JSON of `token`, `user`, as well as a cookie. |
| `POST` | `/api/auth/refresh/{id}` | Refresh cookie | None | A JSON of `token`. |
| `POST` | `/api/auth/logout` | Bearer token and refresh cookie | None | None, and clears the cookie. |
| `GET` | `/api/user/{id}` | Bearer token | None | A JSON of `user`. |
| `GET` | `/api/me` | Bearer token | None | A JSON of `user`. |
| `GET` | `/api/course/{slug}` | None | None | A JSON of `course` and an array of `items` |
| `POST` | `/api/enroll/{slug}` | Bearer token | None | None. |
| `GET` | `/api/image/{course}/{item}/{id}` | Bearer token | None | An image file. |
| `GET` | `/api/audio/{course}/{item}/{id}` | Bearer token | None | An audio file. |

---

## `/api/auth/register` - POST

Registers a new user, returns an access token (valid for 2 hours) and user
record, and sets a refresh token cookie.

### Headers

| Header | Value |
| :---: | :---: |
| `Content-Type` | `application/json` |

### Request body

| Field | Type | Description |
| :---: | :---: | :--- |
| `username` | `string` | The username of the new user. |
| `email` | `string` | The e-mail of the new user. |
| `password` | `string` | The password of the new user. |

### Response

| Field | Type | Description |
| :---: | :---: | :--- |
| `token` | `string` | The access token generated for the user, valid for 2 hours. |
| `user` | `User` | The created user's payload. |

### Examples

#### Request

```json
{
    "username": "xXSOULS_DEVOURERXx",
    "email": "jason@gmail.com",
    "password": "password1234"
}
```

#### Response

```http
HTTP/1.1 200 OK
Set-Cookie: refresh_token=...; HttpOnly; SameSite=Strict; Path=/api/auth
Content-Type: application/json
```

```json
{
    "token": "<jwt-access-token>",
    "user": {
        "id": 1234,
        "username": "xXSOULS_DEVOURERXx",
        "name": null,
        "surname": null,
        "created_at": "2026-12-2511:00:00Z",
        "email": "json@gmail.com",
        "role": "Member",
        "courses": []
    }
}
```

## `/api/auth/login` - POST

Verifies a user's credentials and returns their `User` payload alongside an
access token. It also sets a refresh cookie.

### Headers

| Header | Value |
| :---: | :---: |
| `Content-Type` | `application/json` |

### Request body

| Field | Type | Description |
| :---: | :---: | :--- |
| `username` | `string` | Username of the user requesting the login. |
| `password` | `string` | Password of the user requesting the login. |
| `stay_signed_in` | `bool` | `true` for a 30-day session, `false` for a 1-day session. |

### Response

| Field | Type | Description |
| :---: | :---: | :--- |
| `token` | `string` | The access token generated for the user, valid for 2 hours. |
| `user` | `User` | The logged-in user's payload. |

### Examples

#### Request

```json
{
    "username": "xXSOULS_DEVOURERXx",
    "password": "password1234",
    "stay_signed_in": false
}
```

#### Response

```http
HTTP/1.1 200 OK
Set-Cookie: refresh_token=...; HttpOnly; SameSite=Strict; Path=/api/auth
Content-Type: application/json
```

```json
{
    "token": "<jwt-access-token>",
    "user": {
        "id": 1234,
        "username": "xXSOULS_DEVOURERXx",
        "name": null,
        "surname": null,
        "created_at": "2026-12-2511:00:00Z",
        "email": "json@gmail.com",
        "role": "Member",
        "courses": []
    }
}
```

## `/api/auth/refresh/{id}` - POST

Issues a new access token using the browser's refresh token cookie. Fails if
the cookie is missing or invalid. It expects no request body.

### Headers

| Header | Value |
| :---: | :---: |
| `Cookie` | Refresh cookie managed by the browser. |

### Path parameters

| Parameter | Type | Description |
| :---: | :---: | :--- |
| `id` | `number` | ID of the user requesting a token refresh. |

### Response

| Field | Type | Description |
| :---: | :---: | :--- |
| `token` | `string` | The access token generated for the user, valid for 2 hours. |

### Examples

#### Response

```http
HTTP/1.1 200 OK
Set-Cookie: refresh_token=...; HttpOnly; SameSite=Strict; Path=/api/auth
Content-Type: application/json
```

```json
{
    "token": "<jwt-access-token>"
}
```

## `/api/auth/logout` - POST

Invalidates and clears the refresh cookie so the user is forced to log-in again.
Expects no request body and responds with no JSON body unless it fails.

### Headers

| Header | Value |
| :---: | :---: |
| `Authorization` | `Bearer <jwt-access-token>` |
| `Cookie` | Refresh cookie managed by the browser. |

## `/api/user/{id}` - GET

Fetches a user by ID. Expects no request body.

### Headers

| Header | Value |
| :---: | :---: |
| `Authorization` | `Bearer <jwt-access-token>` |
| `Cookie` | Refresh cookie managed by the browser. |

### Path parameters

| Parameter | Type | Description |
| :---: | :---: | :--- |
| `id` | `number` | The ID of the user whose information to fetch. |

### Response

| Field | Type | Description |
| :---: | :---: | :--- |
| `user` | `User` | The fetched user's payload. |
| `courses` | `Course[]` | The fetched user's enrolled courses. |

### Examples

#### Response

```http
HTTP/1.1 200 OK
Content-Type: application/json
```

```json
{
    "user": {
        "id": 1234,
        "username": "xXSOULS_DEVOURERXx",
        "name": null,
        "surname": null,
        "created_at": "2026-12-2511:00:00Z",
        "email": "json@gmail.com",
        "role": "Member"
    },
    "courses": []
}
```

## `/api/me` - GET

Fetches a user by the access token. Expects no request body.

### Headers

| Header | Value |
| :---: | :---: |
| `Authorization` | `Bearer <jwt-access-token>` |
| `Cookie` | Refresh cookie managed by the browser. |

### Response

| Field | Type | Description |
| :---: | :---: | :--- |
| `user` | `User` | The fetched user's payload. |
| `courses` | `Course[]` | The fetched user's enrolled courses. |

### Examples

#### Response

```http
HTTP/1.1 200 OK
Content-Type: application/json
```

```json
{
    "user": {
        "id": 1234,
        "username": "xXSOULS_DEVOURERXx",
        "name": null,
        "surname": null,
        "created_at": "2026-12-2511:00:00Z",
        "email": "json@gmail.com",
        "role": "Member"
    },
    "courses": []
}
```

## `/api/course/{slug}` - GET

Fetches a course's information and items based on the `slug` provided. Expects
neither a request body, nor any headers.

### Response

| Field | Type | Description |
| :---: | :---: | :--- |
| `course` | `Course` | The course identified by `slug`. |
| `items` | `CourseItem[]` | The items the course provides. |

### Examples

#### Response

```http
HTTP/1.1 200 OK
Content-Type: application/json
```

```json
{
    "course": {
        "id": 2,
        "slug": "spanish-english",
        "from": "English",
        "to": "Spanish"
    },
    "items": []
}
```

## `/api/enroll/{slug}` - POST

Enrolls a user identified by the provided access token into the course
identified by `slug`. Expects no request body and responds with no JSON body
unless it fails.

### Headers

| Header | Value |
| :---: | :---: |
| `Authorization` | `Bearer <jwt-access-token>` |

## `/api/image/{course}/{item}/{id}`

Looks up an image identified by `id` that belongs to the item identified by
`item`, which itself belongs to the course identified by `course`. Expects no
request body.

### Headers

| Header | Value |
| :---: | :---: |
| `Authorization` | `Bearer <jwt-access-token>` |

### Path parameters

| Parameter | Type | Description |
| :---: | :---: | :--- |
| `course` | `number` | The ID of the course the resource belongs to. |
| `item` | `number` | The ID of the item the resource belongs to. |
| `id` | `string` | The UUID of the resource. |

### Response

Responds with a literal image file, not JSON.

## `/api/audio/{course}/{item}/{id}`

Looks up an audio identified by `id` that belongs to the item identified by
`item`, which itself belongs to the course identified by `course`. Expects no
request body.

### Headers

| Header | Value |
| :---: | :---: |
| `Authorization` | `Bearer <jwt-access-token>` |

### Path parameters

| Parameter | Type | Description |
| :---: | :---: | :--- |
| `course` | `number` | The ID of the course the resource belongs to. |
| `item` | `number` | The ID of the item the resource belongs to. |
| `id` | `string` | The UUID of the resource. |

### Response

Responds with a literal audio file, not JSON.
