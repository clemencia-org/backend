# Clemencia's back-end's API's endpoints

This document lists every endpoint this back-end accepts, its functionality,
and a description for its required JSON payload.

For a list of types the back-end uses, see [the types doc](./types.md).

## `/api/register` POST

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

## `/api/login` POST

This endpoint will verify a user's password and return their data if it is
correct.

| Field | Type | Description |
| :---: | :---: | :--- |
| `username` | `string` | The username of the user that's requesting the login. |
| `password` | `string` | The password that the user provided. |

The API will respond back with a `User` payload if successful.
