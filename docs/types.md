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
| `role` | `string` | One of: "Member", "Premium", "Admin". This decides the user's permissions. |
| `courses` | `string[]` | A list of the slugs of the courses the user has registered in. |

## `Course`

This type is a description of a course.

| Field | Type | Description |
| :---: | :---: | :--- |
| `id` | `number` | The ID of the course. |
| `slug` | `string` | The slug of the course. |
| `from` | `Language` | The language in which the course is being learned in. |
| `to` | `Language` | The language the course teaches. |

## `Language`

This type is an alias for `number`, it is an enumeration, an integer ID of a
language.

| Enumeration | ID |
| :---: | :---: |
| English | 0 |
| Spanish | 1 |
| Arabic | 2 |
| French | 3 |
| German | 4 |
| Italian | 5 |
| Portuguese | 6 |
| Chinese | 7 |
| Japanese | 8 |

## `CourseItem`

This type is a description of a course item.

| Field | Type | Description |
| :---: | :---: | :--- |
| `id` | `number` | The ID of the course item. |
| `kind` | `string` | The course item's kind, one of: "Lesson", "Exercise", "Story". |
| `blocks` | `Block[]` | The course item's blocks. |
| `title` | `string` | The course item's title. |

## `Block`

This type describes a course item's contents.

| Field | Type | Description |
| `id` | `number` | The block's ID. |
| `title` | `string?` | The block's title. |
| `body` | `string?` | The block's body. |
| `image` | `string?` | The block's image resource's endpoint. |
| `audio` | `string?` | The block's audio resource's endpoint. |
| `answer` | `string?` | The block's answer, in case it is an exercise. |
| `pool` | `string[15]?` | The block's answer pool, i.e., the pool of possible answers to choose from in case the block represents a multiple choice question. |
| `input` | `boolean` | Whether the block takes text input or not. |
