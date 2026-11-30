import { cleanup, mount, Scroll, signal, View, windowSize } from 'nsh';
import { connectAppHost, type AppHost } from './app-host';
import { Action, colors, Field, Label } from './ui';
import { Workspace } from './Workspace';

function App() {
  const origin = signal('');
  const token = signal('');
  const host = signal<AppHost>();
  const error = signal('');
  const connecting = signal(false);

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
  }
  cleanup(signOut);

  return <View class="flex-1 pt-[env(safe-area-inset-top)] pb-[env(safe-area-inset-bottom)]"
    style={{ backgroundColor: colors().bg }}>
    <If when={host()} else={
      <Scroll style={{ flex: 1 }}>
        <View style={{
          alignSelf: 'center', maxWidth: 480, width: '100%', padding: 24,
          paddingTop: windowSize().width >= 600 ? 64 : 24, gap: 20,
        }}>
          <View style={{ gap: 8 }}>
            <Label text="Pero" bold size={28} />
            <Label text="Research Workspace" size={18} tone="muted" />
          </View>
          <View style={{ padding: 20, gap: 16, borderRadius: 12, backgroundColor: colors().surface }}>
            <Field name="Server origin" value={origin()} set={origin.set} placeholder="https://pero.example.org" />
            <Field name="Project client token" value={token()} set={token.set} masked />
            <If when={error()}><Label text={error()} tone="error" /></If>
            <Action text={connecting() ? 'Connecting…' : 'Connect'} primary disabled={connecting() || !origin().trim() || !token().trim()} onPress={signIn} />
          </View>
        </View>
      </Scroll>
    }>{(current) => <Workspace host={current()} signOut={signOut} />}</If>
  </View>;
}

mount(App);
