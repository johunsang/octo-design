# API Conventions

- RESTful resource naming: plural nouns (`/users`, `/posts`)
- Consistent error response: `{ "error": { "code": "...", "message": "..." } }`
- Validate all external input at system boundaries
- Use appropriate HTTP status codes (400 vs 422 vs 500)
- Paginate list endpoints: `?page=1&limit=20`
- Version APIs when breaking changes are needed
