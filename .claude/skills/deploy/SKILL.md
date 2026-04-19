---
description: Automated deployment pipeline
---

Execute the deployment pipeline:

1. Run the full test suite and ensure all tests pass
2. Run linting and type checking
3. Build the production bundle
4. Create a git tag for the release version
5. Report the deployment status

Stop immediately if any step fails. Do not skip failing tests.
