import { cleanup, mount, openUrl, Scroll, setTheme, signal, Text, View, windowSize } from 'nsh';
import { connectAppHost, type AppHost } from './app-host';
import { LocalPapers } from './LocalPapers';
import { Action, colors, Field, ios, Label } from './ui';
import { Workspace } from './Workspace';
import theme from '../web/src/theme.generated.json';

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
        <Scroll keyboardDismissMode="interactive" keyboardShouldPersistTaps={ios ? 'handled' : undefined} style={{ flex: 1 }}>
          <View style={{
            alignSelf: 'center', maxWidth: 480, width: '100%', paddingHorizontal: ios ? 20 : 16,
            paddingTop: ios ? 4 : windowSize().width >= 600 ? 48 : 8, paddingBottom: 24, gap: 16,
          }}>
            <View style={{ alignSelf: 'flex-start', marginLeft: -12 }}>
              <Action text="‹ Papers" accessibilityLabel="Back to local papers" plain
                disabled={connecting()} onPress={() => { token.set(''); local.set(true); }} />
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
              <Action text={connecting() ? 'Connecting…' : 'Connect'} primary disabled={connecting() || !origin().trim() || !token().trim()} onPress={signIn} />
            </View>
            <If when={ios}>
              <View style={{ alignSelf: 'flex-start', marginLeft: -12 }}>
                <Action text="Privacy policy" plain onPress={showPrivacy} />
              </View>
            </If>
          </View>
        </Scroll>
      }>{(current) => <Workspace host={current()} signOut={signOut} showPrivacy={showPrivacy} openLocal={() => local.set(true)} />}</If>
    }>
      <LocalPapers connected={!!host()} openShared={() => { error.set(''); local.set(false); }} showPrivacy={showPrivacy} />
    </If>
    <If when={privacyError()}><View style={{ padding: 12 }}><Label text={privacyError()} tone="error" /></View></If>
  </View>;
}

if (ios) setTheme({ cssVars: { light: { primary: theme.light.link }, dark: { primary: theme.dark.link } } });
mount(App);
