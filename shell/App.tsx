import { cleanup, mount, openUrl, Scroll, signal, View, windowSize } from 'nsh';
import { connectAppHost, type AppHost } from './app-host';
import { LocalPapers } from './LocalPapers';
import { Action, colors, Field, ios, Label } from './ui';
import { Workspace } from './Workspace';

const privacyPolicy = 'https://github.com/phodal/pero/blob/master/docs/privacy/research-workspace.md';

function App() {
  const origin = signal('');
  const token = signal('');
  const local = signal(true);
  const host = signal<AppHost>();
  const error = signal('');
  const connecting = signal(false);
  const privacyError = signal('');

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
    } catch (err) {
      error.set(err instanceof Error ? err.message : 'Connection failed.');
    } finally {
      connecting.set(false);
    }
  }
  function signOut() {
    host()?.dispose();
    host.set(undefined);
    local.set(true);
  }
  cleanup(signOut);

  return <View class="flex-1 pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)] pl-[env(safe-area-inset-left)] pr-[env(safe-area-inset-right)]"
    style={{ backgroundColor: colors().bg }}>
    <If when={local()} else={
      <If when={host()} else={
        <Scroll keyboardDismissMode="interactive" style={{ flex: 1 }}>
          <View style={{
            alignSelf: 'center', maxWidth: 480, width: '100%', padding: 24,
            paddingTop: windowSize().width >= 600 ? 64 : 24, gap: 20,
          }}>
            <Action text="‹ Papers" accessibilityLabel="Back to local papers" plain
              disabled={connecting()} onPress={() => { token.set(''); local.set(true); }} />
            <Label text="Shared workspace" bold size={24} />
            <View style={{ padding: 20, gap: 16, borderRadius: 12, backgroundColor: colors().surface }}>
              <Field name={ios ? 'Server address' : 'Server origin'} value={origin()} set={origin.set} />
              <Field name="Project client token" value={token()} set={token.set} masked />
              <If when={error()}><Label text={error()} tone="error" /></If>
              <Action text={connecting() ? 'Connecting…' : 'Connect'} primary disabled={connecting() || !origin().trim() || !token().trim()} onPress={signIn} />
            </View>
            <If when={ios}><Action text="Privacy policy" plain onPress={showPrivacy} /></If>
          </View>
        </Scroll>
      }>{(current) => <Workspace host={current()} signOut={signOut} showPrivacy={showPrivacy} openLocal={() => local.set(true)} />}</If>
    }>
      <LocalPapers connected={!!host()} openShared={() => { error.set(''); local.set(false); }} showPrivacy={showPrivacy} />
    </If>
    <If when={privacyError()}><View style={{ padding: 12 }}><Label text={privacyError()} tone="error" /></View></If>
  </View>;
}

mount(App);
