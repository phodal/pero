import { cleanup, mount, openUrl, platform, Scroll, setTheme, signal, Text, UrlScheme, View, windowSize } from 'nsh';
import { DeviceLogin } from '../packages/app-sdk/src/device-login';
import { connectAppHost, controlPlaneOrigin, type AppHost } from './app-host';
import { LocalPapers } from './LocalPapers';
import { Action, colors, DetailsSheet, DetailValue, Field, ios, Label } from './ui';
import { openResearchLink, parseResearchLink, type OpenResearchLink, type ResearchLink } from './research-link';
import { Workspace } from './Workspace';
import theme from '../web/src/theme.generated.json';

const privacyPolicy = 'https://github.com/phodal/pero/blob/master/docs/privacy/research-workspace.md';

function App() {
  const origin = signal('');
  const token = signal('');
  const local = signal(true);
  const host = signal<AppHost>();
  let returnProject: string | undefined;
  const error = signal('');
  const connecting = signal(false);
  const privacyError = signal('');
  const incoming = signal<ResearchLink>();
  const opened = signal<OpenResearchLink>();
  const reviewing = signal(false);
  const opening = signal(false);
  const linkError = signal('');
  cleanup(UrlScheme.on('open', ({ url }) => {
    if (!url.startsWith('pero-research:')) return;
    incoming.set(undefined);
    linkError.set('');
    try { incoming.set(parseResearchLink(url)); }
    catch { linkError.set('This research link is invalid.'); }
    reviewing.set(true);
  }));

  async function openLink() {
    const link = incoming();
    const current = host();
    if (!link || opening()) return;
    if (!current) {
      reviewing.set(false);
      local.set(false);
      return;
    }
    opening.set(true);
    linkError.set('');
    try {
      const result = await openResearchLink(current, link);
      if (current === host() && link === incoming()) {
        local.set(false);
        opened.set(result);
        incoming.set(undefined);
        reviewing.set(false);
      }
    } catch (err) {
      if (link === incoming()) linkError.set(err instanceof Error ? err.message : 'Could not open this link.');
    } finally { opening.set(false); }
  }

  const mobileLogin = ios || platform.os === 'android';
  const login = new DeviceLogin('mobile');
  const waiting = signal(false);
  let loginVersion = 0;

  function cancelLogin() {
    loginVersion++;
    login.cancel();
    waiting.set(false);
  }
  async function beginLogin() {
    error.set('');
    try {
      const service = controlPlaneOrigin(origin() || 'https://app.openpero.com');
      origin.set(service);
      const link = login.begin(service, () => { waiting.set(false); error.set('Sign-in expired. Start again.'); });
      waiting.set(true);
      if (!(await openUrl(link)).opened) throw new Error('Could not open the system browser.');
    } catch (err) {
      cancelLogin();
      error.set(err instanceof Error ? err.message : 'Could not start GitHub sign-in.');
    }
  }
  if (mobileLogin) {
    const stop = UrlScheme.on('open', async ({ url }) => {
      if (!url.startsWith('pero-research-auth:') || !login.pending) return;
      const version = loginVersion;
      try {
        const credential = await login.complete(url);
        const next = await connectAppHost(credential.url, credential.token);
        if (version !== loginVersion) { next.dispose(); return; }
        host.set(next);
        token.set('');
        local.set(false);
        if (incoming()) reviewing.set(true);
      } catch (err) {
        if (version === loginVersion) error.set(err instanceof Error ? err.message : 'GitHub sign-in failed.');
      } finally {
        if (version === loginVersion) waiting.set(login.pending);
      }
    });
    cleanup(stop);
  }

  async function showPrivacy() {
    privacyError.set('');
    try {
      const result = await openUrl(privacyPolicy);
      if (!result.opened) privacyError.set('Unable to open the privacy policy.');
    } catch {
      privacyError.set('Unable to open the privacy policy.');
    }
  }

  async function signIn() {
    if (connecting()) return;
    connecting.set(true);
    error.set('');
    try {
      host.set(await connectAppHost(origin(), token().trim()));
      token.set('');
      if (incoming()) reviewing.set(true);
    } catch (err) {
      error.set(err instanceof Error ? err.message : 'Connection failed.');
    } finally {
      connecting.set(false);
    }
  }
  function signOut() {
    cancelLogin();
    host()?.dispose();
    host.set(undefined);
    returnProject = undefined;
    opened.set(undefined);
    incoming.set(undefined);
    local.set(true);
  }
  cleanup(signOut);

  return <View class="flex-1 pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)]"
    style={{ backgroundColor: colors().bg }}>
    <If when={local()} else={
      <If when={host()} else={
        <Scroll keyboardDismissMode="interactive" keyboardShouldPersistTaps={ios ? 'handled' : undefined} style={{ flex: 1 }}>
          <View style={{
            alignSelf: 'center', maxWidth: 480, width: '100%', paddingHorizontal: ios ? 20 : 16,
            paddingTop: ios ? 4 : windowSize().width >= 600 ? 48 : 8, paddingBottom: 24, gap: 16,
          }}>
            <View style={{ alignSelf: 'flex-start', marginLeft: -12 }}>
              <Action text="‹ Papers" accessibilityLabel="Back to local papers" plain
                disabled={connecting()} onPress={() => { cancelLogin(); token.set(''); local.set(true); }} />
            </View>
            <If when={ios} else={<Label text="Shared workspace" bold size={28} />}>
              <Text role="header" accessibilityLevel={1} style={{ fontSize: 34, fontWeight: '700', color: colors().text }}>Shared workspace</Text>
            </If>
            <View style={{
              gap: 16, padding: ios ? 0 : 16, borderRadius: 14, borderWidth: ios ? 0 : 1,
              borderColor: colors().border, backgroundColor: ios ? colors().bg : colors().surface,
            }}>
              <View style={{
                gap: ios ? 8 : 16, padding: ios ? 16 : 0,
                borderRadius: ios ? 16 : 0, backgroundColor: colors().surface,
              }}>
                <Field name={ios ? 'Server address' : 'Server origin'} value={origin()} set={origin.set} grouped={ios} />
                <If when={ios}><View style={{ height: 0.5, backgroundColor: colors().border }} /></If>
                <Field name="Project client token" value={token()} set={token.set} grouped={ios} masked />
              </View>
              <If when={error()}>
                <View role="alert" style={{ backgroundColor: colors()['error-bg'], borderRadius: 8, padding: 12 }}>
                  <Label text={error()} tone="error" />
                </View>
              </If>
              <If when={mobileLogin}>
                <Action text={waiting() ? 'Cancel GitHub sign-in' : 'Sign in with GitHub'} primary
                  disabled={connecting()} onPress={() => waiting() ? cancelLogin() : void beginLogin()} />
              </If>
              <Action text={connecting() ? 'Connecting…' : 'Connect'} primary={!mobileLogin} disabled={waiting() || connecting() || !origin().trim() || !token().trim()} onPress={signIn} />
            </View>
            <If when={ios}>
              <View style={{ alignSelf: 'flex-start', marginLeft: -12 }}>
                <Action text="Privacy policy" plain onPress={showPrivacy} />
              </View>
            </If>
          </View>
        </Scroll>
      }>{(current) => <Workspace host={current()} opened={opened()} consumeLink={() => opened.set(undefined)} signOut={signOut} showPrivacy={showPrivacy} initialProject={returnProject} openLocal={project => { returnProject = project; local.set(true); }} />}</If>
    }>
      <LocalPapers connected={!!host()} openShared={() => { error.set(''); local.set(false); }} showPrivacy={showPrivacy} />
    </If>
    <DetailsSheet title="Research link" open={reviewing()} close={() => { reviewing.set(false); incoming.set(undefined); }}>
      <If when={incoming()}>{link => <>
        <DetailValue label="Server" value={link().origin} />
        <DetailValue label="Project" value={link().project} />
        <DetailValue label={link().kind === 'paper' ? 'Paper ID' : 'Run ID'} value={link().id} />
        <Action text={opening() ? 'Opening…' : !host() ? 'Connect to open link' : link().kind === 'paper' ? 'Open paper revision' : 'Open run'}
          primary disabled={opening()} onPress={openLink} />
      </>}</If>
      <If when={linkError()}>{message => <Label text={message()} tone="error" />}</If>
    </DetailsSheet>
    <If when={privacyError()}><View style={{ padding: 12 }}><Label text={privacyError()} tone="error" /></View></If>
  </View>;
}

if (ios) setTheme({ cssVars: { light: { primary: theme.light.link }, dark: { primary: theme.dark.link } } });
mount(App);
