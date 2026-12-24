# API endpoints

This document lists every endpoint this back-end accepts, its functionality,
and a description for its required JSON payload.

For a list of types the back-end uses, see [the types doc](./types.md).

## `/api/auth/register` POST

This endpoint will register a new user with the provided information.

| Field | Type | Description |
| :---: | :---: | :--- |
| `username` | `string` | The username of the new user. |
| `email` | `string` | The e-mail of the new user. |
| `password` | `string` | The password of the new user. |

The API will respond back as follows if no errors occur:

| Field | Type | Description |
| `token` | `string` | The authorization token of the user, valid for 2 hours. |
| `user` | `User` | The created user's payload. |

This operation provides a refresh token cookie to the browser.

## `/api/auth/login` POST

This endpoint will verify a user's password and return their data if it is
correct.

| Field | Type | Description |
| :---: | :---: | :--- |
| `username` | `string` | The username of the user that's requesting the login. |
| `password` | `string` | The password that the user provided. |
| `stay_signed_in` | `boolean` | Whether the user would like to stay signed in, which validates a session for the next 30 days. If false, the session is valid for only 1 day. |

The API will respond back with a `User` payload if successful.

This operation provides a refresh token cookie to the browser.

## `/api/auth/refresh` POST

This endpoint will refresh a user's access token and return the new one.

| Field | Type | Description |
| :---: | :---: | :--- |
| `user_id` | `number` | The ID of the user that's requesting an access token refresh. |

The API will respond back with a `token` string that represents the new access
token. If a refresh token cookie is not provided by the browser, then this
operation will fail.

## `/api/user/{id}` GET

This endpoint will attempt to get the user with ID `id`. It expects no JSON body
but requires a `Bearer` token which is provided by: `/api/auth/login`,
`/api/auth/register`, and `/api/auth/refresh` as an access token.

## `/api/me` GET

This endpoint will attempt to find the user that holds the access token provided
as the `Bearer` token which is provided by: `/api/auth/login`,
`/api/auth/register`, and `/api/auth/refresh`.

## `/api/logout` POST

This endpoint does not expect a JSON body, only a bearer authorization as well
as a refresh token cookie. It will delete a refresh cookie and make it invalid,
so a user must login again in the next session.
