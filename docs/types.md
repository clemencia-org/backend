# API types

This document lists every type this back-end uses.

## `User`

This type is a description of a user's data.

| Field | Type | Description |
| :---: | :---: | :--- |
| `id` | `number` | The ID of the user. |
| `username` | `string` | The username of the user. |
| `name` | `string?` | The user's first name. |
| `surname` | `string?` | The user's surname. |
| `created_at` | `string` | The RFC 3339 format of the time the user was added to the server's database. |
| `email` | `string` | The e-mail of the user. |
| `role` | `number` | One of: 0 (member), 1 (premium), 2 (admin). This decides the user's permissions. |
| `courses` | `list<string>` | A list of the slugs of the courses the user has registered in. |
