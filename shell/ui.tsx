import { colorScheme, fontScale, platform, Text, View } from 'nsh';
import { Button, Input } from 'nsh/base';
import theme from '../web/src/theme.generated.json';

export const colors = () => theme[colorScheme()];
export const ios = platform.os === 'ios';
const controlHeight = () => ios ? Math.max(44, Math.ceil(22 * fontScale()) + 18) : 42;

export function Label(props: { text: string; tone?: 'muted' | 'error'; size?: number; bold?: boolean }) {
  return <Text style={{
    fontSize: props.size ?? 14, fontWeight: props.bold ? '600' : '400',
    color: props.tone === 'error' ? colors().error : props.tone === 'muted' ? colors()['text-muted'] : colors().text,
  }}>{props.text}</Text>;
}

export function Action(props: { text: string; onPress: () => void; primary?: boolean; selected?: boolean; disabled?: boolean }) {
  // An appearance adapter for the NSH base Button.
  return <Button
    accessibilityLabel={props.text}
    onPress={props.onPress}
    disabled={props.disabled}
    selected={props.selected}
    style={{
      minHeight: controlHeight(), minWidth: ios ? 44 : undefined, paddingLeft: 12, paddingRight: 12, borderRadius: 8,
      justifyContent: 'center',
      backgroundColor: props.disabled ? colors().disabled : props.primary ? colors().action :
        props.selected ? colors()['surface-pressed'] : colors()['surface-muted'],
    }}
    hoverStyle={{ backgroundColor: props.primary ? colors()['action-hover'] : colors()['surface-hover'] }}
    focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}
  >
    <Text style={{ fontSize: 14, fontWeight: props.selected ? '600' : '400',
      color: props.disabled ? colors()['disabled-text'] : props.primary ? colors()['on-action'] : colors().text,
    }}>{props.text}</Text>
  </Button>;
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
