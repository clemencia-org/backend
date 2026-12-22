# Clemencia's back-end's API's types

This document lists every type this back-end uses.

## `User`

This type is a description of a user's data.

| Field | Type | Description |
| :---: | :---: | :--- |
| `username` | `string` | The username of the user. |
| `email` | `string` | The e-mail of the user. |
| `id` | `number` | The ID of the user. |
| `languages` | `list<(number, number)>` | A list of the user's studied languages. |
