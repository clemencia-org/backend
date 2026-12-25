# API

The format for any JSON description will be as follows:

| Field | Type | Description |
| :---: | :---: | :--- |
| `name` | `T` | `name` is required and its value is required with type `T`. |
| `name` | `T?` | `name` is required but its value may be `null`. |
| `name?` | `T` | `name` is optional but its value is required with type `T`. |
| `name?` | `T?` | `name` is optional and its value may be `null`. |

As for header descriptions:

| Header | Value |
| :---: | :---: |
| `Header-Name` | The header's exact value or a description of it. |
