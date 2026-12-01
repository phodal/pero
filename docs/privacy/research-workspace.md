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
- Choosing **Add PDF to project** sends the selected file, its name and its
  digest to the shared project. Members with the appropriate grant can read
  that Paper revision. **Import PDF** in the local library stores a local copy.
- In a shared Paper's source details, **Keep on this device** saves its exact
  PDF revision under the signed-in server, account and project. While signed
  in you can open it offline. The app checks the digest each time and checks
  access when connected. A revoked project removes its downloads on the next
  access check. Choose **Remove** in Papers to delete a download yourself.
- Run drafts can include the prompt, acceptance criteria and selected Worker.
  The app saves these on this device under your server, account and project so
  you can resume the draft or check a dispatch receipt. You can discard a draft
  from Runs.
- When an enrolled Worker requests a command review, its owner can see the
  command, working directory and sandbox restrictions. The server records the
  owner's decision for that request. Optional approval notifications show a
  generic message on the device. Copying a Notebook reference puts the selected
  artifact's project, location and revision on the system clipboard.
- When you choose to share a Paper or Run link, the system share sheet receives
  the server address, project and object identifiers, and the revision or Run
  generation. Opening it uses the recipient’s own project access to retrieve the object.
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
