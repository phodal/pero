import { colorScheme, fontScale, type JSX, platform, Scroll, Text, View } from 'nsh';
import { Button, Dialog, Input, MenuButton, type MenuButtonItem } from 'nsh/base';
import theme from '../web/src/theme.generated.json';

export const colors = () => theme[colorScheme()];
export const ios = platform.os === 'ios';
const controlHeight = () => ios ? Math.max(44, Math.ceil(22 * fontScale()) + 18) : 42;

export function Label(props: { text: string; tone?: 'muted' | 'error'; size?: number; bold?: boolean; lines?: number }) {
  return <Text style={{
    fontSize: props.size ?? 14, fontWeight: props.bold ? '600' : '400',
    numberOfLines: props.lines, textOverflow: props.lines ? 'ellipsis' : undefined,
    color: props.tone === 'error' ? colors().error : props.tone === 'muted' ? colors()['text-muted'] : colors().text,
  }}>{props.text}</Text>;
}

export function Action(props: {
  text: string; onPress: () => void; primary?: boolean; selected?: boolean; disabled?: boolean;
  plain?: boolean; accessibilityLabel?: string;
}) {
  // An appearance adapter for the NSH base Button.
  return <Button
    accessibilityLabel={props.accessibilityLabel ?? props.text}
    onPress={props.onPress}
    disabled={props.disabled}
    selected={props.selected}
    style={{
      minHeight: controlHeight(), minWidth: ios ? 44 : undefined, paddingLeft: 12, paddingRight: 12, borderRadius: 8,
      justifyContent: 'center',
      backgroundColor: props.disabled ? colors().disabled : props.primary ? colors().action :
        props.selected ? colors()['surface-pressed'] : props.plain ? 'transparent' : colors()['surface-muted'],
    }}
    hoverStyle={{ backgroundColor: props.primary ? colors()['action-hover'] : colors()['surface-hover'] }}
    focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}
  >
    <Text style={{ fontSize: 14, fontWeight: props.selected ? '600' : '400',
      color: props.disabled ? colors()['disabled-text'] : props.primary ? colors()['on-action'] :
        props.plain && !props.selected ? colors().link : colors().text,
    }}>{props.text}</Text>
  </Button>;
}

export function NameStatusRow(props: { name: string; status?: string; onPress: () => void; disabled?: boolean }) {
  return <View style={{ flexDirection: 'row', alignItems: 'center', gap: 12, justifyContent: 'space-between' }}>
    <View style={{ flex: 1, minWidth: 0 }}>
      <Action text={props.name} onPress={props.onPress} disabled={props.disabled} />
    </View>
    <If when={props.status}><Label text={props.status ?? ''} tone="muted" /></If>
  </View>;
}

export function MoreMenu(props: { label: string; items: MenuButtonItem[]; select: (id: string) => void }) {
  return <MenuButton accessibilityLabel={props.label} items={props.items} onSelect={({ id }) => props.select(id)}
    style={{ minWidth: 44, minHeight: controlHeight(), alignItems: 'center', justifyContent: 'center' }}>
    <Text style={{ fontSize: 23, fontWeight: '600', color: colors().link }}>⋯</Text>
  </MenuButton>;
}

export function DetailsSheet(props: { title: string; open: boolean; close: () => void; children: JSX.Element }) {
  return <Dialog open={props.open} presentation="pageSheet" detents={['medium', 'large']} grabber
    accessibilityLabel={props.title} onOpenChange={({ open }) => { if (!open) props.close(); }}
    style={{ flex: 1, gap: 8, paddingHorizontal: 20, paddingTop: 16, backgroundColor: colors().surface }}>
    <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
      <Label text={props.title} size={20} bold />
      <Action text="Done" plain onPress={props.close} />
    </View>
    <Scroll style={{ flex: 1 }}>
      <View style={{ gap: 16, paddingBottom: 20 }}>{props.children}</View>
    </Scroll>
  </Dialog>;
}

export function DetailValue(props: { label: string; value: string }) {
  return <View style={{ gap: 4 }}>
    <Label text={props.label} bold />
    <View selectable><Label text={props.value} tone="muted" /></View>
  </View>;
}

export function Field(props: { name: string; value: string; set: (value: string) => void; masked?: boolean; multiline?: boolean; placeholder?: string }) {
  return <View style={{ gap: 4 }}>
    <Label text={props.name} bold />
    <Input
      accessibilityLabel={props.name} value={props.value} placeholder={props.placeholder}
      masked={props.masked} multiline={props.multiline} onChange={({ value }) => props.set(value)}
      autoCorrect={props.multiline ?? false} autoCapitalize={props.multiline ? 'sentences' : 'none'}
      autoComplete={props.masked ? 'off' : undefined}
      style={{
        height: props.multiline ? controlHeight() * 2 : controlHeight(), fontSize: 14, color: colors().text,
        borderColor: colors()['input-border'], borderWidth: 1, borderRadius: 8,
        paddingLeft: 10, paddingRight: 10, backgroundColor: colors().surface,
      }}
      focusStyle={{ borderColor: colors().focus }}
    />
  </View>;
}
