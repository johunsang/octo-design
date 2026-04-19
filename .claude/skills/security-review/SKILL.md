---
description: Perform a comprehensive security audit of the codebase
---

Audit this codebase for security vulnerabilities:

1. **OWASP Top 10**: Check for SQL injection, XSS, CSRF, broken auth, etc.
2. **Dependencies**: Check for known CVEs in dependencies
3. **Secrets**: Scan for hardcoded API keys, tokens, passwords
4. **Auth/Authz**: Review authentication and authorization logic
5. **Data exposure**: Check for sensitive data in logs, errors, responses

For each finding, report: severity (critical/high/medium/low), location (file:line), description, and remediation.
