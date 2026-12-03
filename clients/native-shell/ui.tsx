import { t } from 'nsh/i18n';
import { colorScheme, fontScale, Image, type JSX, platform, Scroll, signal, Text, View, windowSize } from 'nsh';
import { Button, Dialog, Input, MenuButton, type MenuButtonItem } from 'nsh/base';
import theme from '../web/src/theme.generated.json';
import type { TaskStatus } from '../../protocol/generated/remote';
import checkIcon from './assets/icons.generated/check.svg';
import closeIcon from './assets/icons.generated/x.svg';
import clockIcon from './assets/icons.generated/clock.svg';
import warningIcon from './assets/icons.generated/alert-circle.svg';
import observatory from './assets/observatory.svg';

export const colors = () => theme[colorScheme()];
export const ios = platform.os === 'ios';
export const mobileResearchSurface = (compact: boolean) => compact && (ios || (platform.os === 'web' && windowSize().width < 600));
const controlHeight = () => ios ? Math.max(44, Math.ceil(22 * fontScale()) + 18) : 44;

type StatusTone = 'neutral' | 'info' | 'success' | 'warning' | 'error';
type RunStatusPresentation = { label: string; tone: StatusTone; icon?: typeof checkIcon };

const runStatuses: Record<TaskStatus, RunStatusPresentation> = {
  draft: { label: 'draft', tone: 'neutral' },
  queued: { label: 'queued', tone: 'neutral', icon: clockIcon },
  running: { label: 'running', tone: 'info' },
  cancel_requested: { label: 'cancelling', tone: 'warning', icon: clockIcon },
  succeeded: { label: 'succeeded', tone: 'success', icon: checkIcon },
  failed: { label: 'failed', tone: 'error', icon: closeIcon },
  cancelled: { label: 'cancelled', tone: 'neutral', icon: closeIcon },
  reconcile: { label: 'reconciliation', tone: 'warning', icon: warningIcon },
};

export function runStatusPresentation(status: TaskStatus): RunStatusPresentation {
  const value = Object.hasOwn(runStatuses, status) ? runStatuses[status] : { label: 'unknown_status', tone: 'neutral' as const };
  return { ...value, label: t(value.label) };
}

function timelineInk(status: TaskStatus) {
  const { tone } = runStatusPresentation(status);
  return status === 'running' ? colors()['accent-text'] : tone === 'neutral' ? colors()['text-muted'] : colors()[tone];
}

export function RunTimelineStatus(props: { status: TaskStatus }) {
  return <Text style={{ color: timelineInk(props.status), fontSize: 13, fontFamily: 'Menlo',
    fontWeight: '600', letterSpacing: 1 }}>{runStatusPresentation(props.status).label.toUpperCase()}</Text>;
}

export function RunTimelineMarker(props: { status: TaskStatus }) {
  const appearance = () => runStatusPresentation(props.status);
  const rail = () => ({ flex: 1, minHeight: 4, width: 1.5, backgroundColor: colors().border });
  return <View accessibilityElementsHidden style={{ alignSelf: 'stretch', width: 26, flexShrink: 0,
    alignItems: 'center', gap: 4 }}>
    <View style={rail()} />
    <View style={{ width: props.status === 'running' ? 25 : 19, height: props.status === 'running' ? 25 : 19,
      borderRadius: 13, borderWidth: 1.5, borderColor: timelineInk(props.status),
      backgroundColor: appearance().icon ? timelineInk(props.status) : 'transparent',
      alignItems: 'center', justifyContent: 'center' }}>
      <If when={appearance().icon} else={<If when={props.status === 'running'}>
        <View style={{ width: 10, height: 10, borderRadius: 5, backgroundColor: timelineInk(props.status) }} />
      </If>}>{(icon) =>
        <Image src={icon()} style={{ width: 13, height: 13, tintColor: colors().bg }} />
      }</If>
    </View>
    <View style={rail()} />
  </View>;
}

export function ObservatoryBackdrop(props: { subdued: boolean }) {
  return <View accessibilityElementsHidden style={{ position: 'absolute', left: 0, right: 0, bottom: 0, top: 0,
    pointerEvents: 'none', justifyContent: 'flex-end', alignItems: 'flex-end', overflow: 'hidden' }}>
    <Image src={observatory} style={{ width: '100%', maxWidth: 560, aspectRatio: 1.6, maxHeight: '45%',
      objectFit: 'contain', objectPosition: 'right bottom',
      opacity: colorScheme() === 'dark' ? (props.subdued ? 0.46 : 0.92) : (props.subdued ? 0.08 : 0.15) }} />
  </View>;
}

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
      minHeight: controlHeight(), minWidth: ios ? 44 : undefined,
      paddingHorizontal: ios && props.primary ? 18 : 12, borderRadius: ios && props.primary ? 22 : 8,
      justifyContent: 'center',
      backgroundColor: props.disabled ? colors().disabled : props.primary ? colors().action :
        props.selected ? colors()['surface-pressed'] : props.plain ? 'transparent' : colors()['surface-muted'],
    }}
    hoverStyle={{ backgroundColor: props.primary ? colors()['action-hover'] : colors()['surface-hover'] }}
    activeStyle={{ backgroundColor: props.primary ? colors()['action-pressed'] : colors()['surface-pressed'] }}
    focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}
  >
    <Text style={{ fontSize: ios ? 16 : 14, fontWeight: props.selected || props.primary ? '600' : '400',
      textAlign: props.primary ? 'center' : undefined,
      color: props.disabled ? colors()['disabled-text'] : props.primary ? colors()['on-action'] :
        props.plain && !props.selected ? colors().link : colors().text,
    }}>{props.text}</Text>
  </Button>;
}

export function RowGroup(props: { children: JSX.Element; plain?: boolean }) {
  return <View style={{
    padding: ios || props.plain ? 0 : 4, backgroundColor: props.plain ? 'transparent' : colors().surface,
    borderColor: colors().border, borderWidth: ios || props.plain ? 0 : 1,
    borderRadius: props.plain ? 0 : ios ? 16 : 12, overflow: ios && !props.plain ? 'hidden' : undefined,
  }}>{props.children}</View>;
}

export function StatusChip(props: { text: string; tone?: StatusTone; plain?: boolean }) {
  const palette = () => {
    const theme = colors();
    const tone = props.tone ?? 'neutral';
    return tone === 'neutral'
      ? { text: theme['text-muted'], background: theme['surface-muted'] }
      : { text: theme[tone], background: theme[`${tone}-bg`] };
  };
  return <View style={{
    alignSelf: 'flex-start', paddingHorizontal: props.plain ? 0 : ios ? 10 : 8, paddingVertical: props.plain ? 0 : 4,
    borderRadius: ios ? 12 : 7,
    backgroundColor: props.plain ? 'transparent' : palette().background,
  }}>
    <Text style={{ color: palette().text, fontSize: ios ? 13 : 12, fontWeight: '600' }}>{props.text}</Text>
  </View>;
}

export function NameStatusRow(props: {
  name: string; status?: string; tone?: StatusTone; onPress: () => void;
  disabled?: boolean; divider?: boolean; plain?: boolean;
}) {
  return <>
    <If when={ios && props.divider}>
      <View style={{ height: 0.5, marginHorizontal: props.plain ? 0 : 16, backgroundColor: colors().border }} />
    </If>
    <Button accessibilityLabel={props.status ? `${props.name}, ${props.status}` : props.name}
      onPress={props.onPress} disabled={props.disabled}
      style={{
        flexDirection: 'row', alignItems: 'center', gap: ios ? 12 : 10,
        minHeight: ios ? Math.max(props.plain ? 50 : 54, controlHeight()) : controlHeight(),
        paddingHorizontal: props.plain ? 0 : ios ? 16 : 12, paddingVertical: ios ? 10 : 8,
        borderRadius: ios ? 0 : 8,
        backgroundColor: props.disabled && !ios ? colors().disabled : 'transparent',
      }}
      hoverStyle={{ backgroundColor: colors()['surface-hover'] }}
      activeStyle={{ backgroundColor: colors()['surface-pressed'] }}
      focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}>
      <Text style={{
        flex: 1, minWidth: 0, fontSize: ios ? 17 : 14, fontWeight: ios ? '400' : '500',
        color: props.disabled ? colors()['disabled-text'] : colors().text,
      }}>{props.name}</Text>
      <If when={props.status}>{(status) =>
        <View style={{ maxWidth: '45%' }}><StatusChip text={status()} tone={props.tone} plain={props.plain} /></View>
      }</If>
      <Text style={{ color: colors()['text-muted'], fontSize: ios ? 21 : 18 }}>›</Text>
    </Button>
  </>;
}

export function MoreMenu(props: {
  label: string; items: MenuButtonItem[]; select: (id: string) => void;
  triggerText?: string; title?: string; disabled?: boolean;
}) {
  const open = signal(false);
  const style = () => ({
    minWidth: props.triggerText ? 0 : 44, minHeight: controlHeight(), flexShrink: props.triggerText ? 1 : 0,
    flexDirection: 'row' as const, alignItems: 'center' as const, justifyContent: 'center' as const, gap: 8,
    borderRadius: ios && !props.triggerText ? 22 : undefined,
    glassEffect: ios && !props.triggerText ? 'regular' as const : undefined,
  });
  const trigger = () => <If when={props.triggerText} else={
    <Text style={{ fontSize: 23, fontWeight: '600', color: colors().link }}>⋯</Text>
  }>{(text) => <>
    <Text style={{ fontSize: 18, fontWeight: '600', color: colors().text,
      flexShrink: 1, numberOfLines: 1, textOverflow: 'ellipsis' }}>{text()}</Text>
    <Text style={{ fontSize: 16, color: colors().link }}>⌄</Text>
  </>}</If>;

  if (platform.os !== 'web') {
    return <MenuButton accessibilityLabel={props.label} disabled={props.disabled} items={props.items}
      onSelect={({ id }) => props.select(id)} style={style()}>{trigger()}</MenuButton>;
  }
  return <>
    <Button accessibilityLabel={props.label} disabled={props.disabled} onPress={() => open.set(true)}
      style={style()} activeStyle={{ backgroundColor: colors()['surface-pressed'] }}
      focusVisibleStyle={{ borderWidth: 2, borderColor: colors().focus }}>{trigger()}</Button>
    <DetailsSheet title={props.title ?? props.label} open={open()} close={() => open.set(false)}>
      <Each of={props.items} key={item => item.id}>{(item) =>
        <Action text={item().label} plain selected={item().checked === true} disabled={item().disabled}
          onPress={() => { open.set(false); props.select(item().id); }} />
      }</Each>
    </DetailsSheet>
  </>;
}

export function DetailsSheet(props: { title: string; open: boolean; close: () => void; children: JSX.Element }) {
  return <Dialog open={props.open} presentation="pageSheet" detents={['medium', 'large']} grabber
    accessibilityLabel={props.title} onOpenChange={({ open }) => { if (!open) props.close(); }}
    style={{ flex: 1, gap: 8, paddingHorizontal: 20, paddingTop: 16, backgroundColor: colors().surface }}>
    <View style={{ flexDirection: 'row', alignItems: 'center', justifyContent: 'space-between', gap: 8 }}>
      <Label text={props.title} size={ios ? 22 : 20} bold />
      <Action text={t('done')} plain onPress={props.close} />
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

export function Field(props: {
  name: string; value: string; set: (value: string) => void;
  masked?: boolean; multiline?: boolean; placeholder?: string; grouped?: boolean;
}) {
  return <View style={{ gap: 4 }}>
    <Label text={props.name} bold />
    <Input
      accessibilityLabel={props.name} value={props.value} placeholder={props.placeholder}
      masked={props.masked} multiline={props.multiline} onChange={({ value }) => props.set(value)}
      autoCorrect={props.multiline ?? false} autoCapitalize={props.multiline ? 'sentences' : 'none'}
      autoComplete={props.masked ? 'off' : undefined}
      style={{
        height: props.multiline ? controlHeight() * 2 : controlHeight(), fontSize: ios ? 16 : 14, color: colors().text,
        borderColor: props.grouped ? 'transparent' : colors()['input-border'], borderWidth: 1, borderRadius: 8,
        paddingHorizontal: props.grouped ? 0 : 10, backgroundColor: colors().surface,
      }}
      focusStyle={{ borderColor: colors().focus }}
    />
  </View>;
}
