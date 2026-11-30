# Pero Research Workspace Privacy Policy

The local paper library works offline and without an account. PDFs imported
from Files are copied into the app's local storage. Opening a local copy sends
no document data to a workspace server.

You can also connect to a shared workspace on a server you choose. Your
workspace administrator issues the project token and controls access.

- The app sends the token to the configured server to authorize requests. It
  reads your workspace identity, projects, Paper revisions, Run status and
  artifacts. When you submit a Run, its inputs and execution options go to
  that server and may be sent to the Worker and agent provider selected by
  your workspace.
- The app keeps the connection token in memory while connected. Disconnecting
  or closing the app ends the local session. The app does not use advertising,
  cross-service tracking, or analytics.
- Your workspace administrator controls retention and deletion of server-side
  records. Contact them to request access or deletion, or to revoke your token.
  Avoid including secrets or personal data in Run instructions and attachments
  unless your workspace has approved their use.

For questions about the app's data handling, contact the maintainer via the
[Pero repository](https://github.com/phodal/pero). Keep tokens and private
workspace data out of public reports.
