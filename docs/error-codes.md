# Error codes

This file documents the various error codes returned by an unsuccessful server
operation.

---

| Code | Name | Description |
| :---: | :---: | :--- |
| 0 | `Unknown` | A general or unknown error. |
| 1 | `FailedToHashPassword` | Hashing a password before storing it failed. |
| 2 | `FailedToGetRandomNumber` | Reading a random number from the system RNG failed. |
| 3 | `UserNotFound` | The requested username does not have an associated user stored. |
| 4 | `DB` | A database error occurred. |
| 5 | `InvalidPayload` | The provided JSON body is incorrect for the requested endpoint. |
| 6 | `InvalidEndpoint` | The requested endpoint is not handled by the server. |
| 7 | `UsernameAlreadyExists` | A user with the provided username already exists and a new one cannot be created. |
| 8 | `PasswordIncorrect` | The provided password is incorrect. |
| 9 | `NoRefreshCookieProvided` | A refresh cookie was not provided with the request. |
| 10 | `InvalidRefreshToken` | The provided refresh token is expired, never existed, or incorrect for the requested user. |
| 11 | `CouldNotDecodeHex` | The provided refresh token's hex could not be decoded. |
| 12 | `InvalidAccessToken` | The provided access never existed or was created for a different user. |
| 13 | `CourseNotFound` | The requested course slug does not have an associated course stored. |
| 14 | `InvalidRole` | The provided role ID is invalid. |
| 15 | `InvalidLanguage` | The provided language ID is invalid. |
| 16 | `IO` | An I/O error occurred in the server. |
| 17 | `InvalidCourseItemKind` | The provided course item kind is invalid. |
| 18 | `UserAlreadyEnrolledInCourse` | The user has already enrolled in the requested course. |
