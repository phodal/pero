#import <AppKit/AppKit.h>
#import <dlfcn.h>

// All calls run on the GPUI main thread. The panel owns clicks, never
// activates the app underneath and never asks for a global event monitor.
typedef struct { double x, y, endX, endY; int state; bool add; } SelectionPointer;
static SelectionPointer pointer;
static pid_t hoverPID;
static CGWindowID hoverID;
static NSRect hoveredWindow;
static NSMutableArray<NSPanel *> *panels;
static NSBox *highlight;
static NSTextField *hint;
static NSString *instructions;

static NSPoint screenPoint(NSPoint p) {
    return NSMakePoint(p.x, NSMaxY(NSScreen.screens.firstObject.frame) - p.y);
}

@interface PeroPickPanel : NSPanel
@end
@implementation PeroPickPanel
- (BOOL)canBecomeKeyWindow { return YES; }
- (void)sendEvent:(NSEvent *)event {
    if (pointer.state < 0) return;
    if ((event.type == NSEventTypeKeyDown && event.keyCode == 53) || event.type == NSEventTypeRightMouseDown) {
        // The helper may still be inspecting a slow AX tree. Release the desktop now.
        pointer.state = -1;
        for (NSPanel *panel in panels) [panel orderOut:nil];
        return;
    }
    NSPoint p = screenPoint([self convertPointToScreen:event.locationInWindow]);
    switch (event.type) {
        case NSEventTypeKeyDown:
            return;
        case NSEventTypeLeftMouseDown:
            pointer = (SelectionPointer){p.x,p.y,p.x,p.y,1,false};
            return;
        case NSEventTypeLeftMouseDragged:
        case NSEventTypeLeftMouseUp:
            if (pointer.state == 1) {
                pointer.endX = p.x;
                pointer.endY = p.y;
                pointer.add = (event.modifierFlags & NSEventModifierFlagShift) != 0;
                if (event.type == NSEventTypeLeftMouseUp) pointer.state = 2;
            }
            return;
        case NSEventTypeScrollWheel:
            // Forward only the user's wheel gesture in the inspected window.
            if (pointer.state == 0 && hoverPID > 0 && NSPointInRect(p, hoveredWindow) && event.CGEvent) {
                // Match WindowInput::post. A PID-only post keeps the overlay's
                // window number, so AppKit drops the event at the destination.
                void (*setLocal)(CGEventRef, CGPoint) = dlsym(RTLD_DEFAULT, "CGEventSetWindowLocation");
                if (!setLocal) return;
                CGEventRef wheel = CGEventCreateCopy(event.CGEvent);
                if (!wheel) return;
                CGEventSetIntegerValueField(wheel, (CGEventField)51, hoverID);
                CGEventSetLocation(wheel, p);
                setLocal(wheel, CGPointMake(p.x - NSMinX(hoveredWindow), p.y - NSMinY(hoveredWindow)));
                CGEventPostToPid(hoverPID, wheel);
                CFRelease(wheel);
            }
            return;
        default:
            [super sendEvent:event];
    }
}
@end

void pero_pick_end(void) {
    for (NSPanel *panel in panels) [panel orderOut:nil];
    panels = nil;
    hint = nil;
    highlight = nil;
    hoverPID = 0;
    pointer = (SelectionPointer){0};
}
void pero_pick_begin(const char *help) {
    pero_pick_end();
    panels = [NSMutableArray array];
    highlight = [NSBox new];
    highlight.boxType = NSBoxCustom;
    highlight.cornerRadius = 5;
    highlight.borderWidth = 1.5;
    highlight.borderColor = NSColor.systemBlueColor;
    highlight.fillColor = [NSColor.systemBlueColor colorWithAlphaComponent:0.17];
    instructions = [NSString stringWithUTF8String:help];
    hint = [NSTextField labelWithString:instructions];
    hint.font = [NSFont systemFontOfSize:13 weight:NSFontWeightMedium];
    hint.drawsBackground = YES;
    hint.backgroundColor = NSColor.windowBackgroundColor;
    hint.alignment = NSTextAlignmentCenter;
    [hint sizeToFit];
    hint.wantsLayer = YES;
    hint.layer.cornerRadius = 8;
    hint.layer.masksToBounds = YES;
    for (NSScreen *screen in NSScreen.screens) {
        NSPanel *panel = [[PeroPickPanel alloc] initWithContentRect:screen.frame
            styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
            backing:NSBackingStoreBuffered defer:NO];
        panel.opaque = NO;
        panel.backgroundColor = [NSColor colorWithWhite:0 alpha:0.01];
        panel.hasShadow = NO;
        panel.level = NSStatusWindowLevel;
        panel.hidesOnDeactivate = NO;
        panel.releasedWhenClosed = NO;
        panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces |
            NSWindowCollectionBehaviorFullScreenAuxiliary | NSWindowCollectionBehaviorIgnoresCycle;
        [panel orderFrontRegardless];
        [panels addObject:panel];
    }
    [panels.firstObject makeKeyWindow];
}
void pero_pick_consume(void) {
    pointer = (SelectionPointer){0};
}
void pero_pick_status(size_t count, const char *message) {
    NSString *status = message ? [NSString stringWithUTF8String:message] : instructions;
    hint.stringValue = [NSString stringWithFormat:@"✓ %zu   %@", count, status];
}
SelectionPointer pero_pick_pointer(void) {
    if (pointer.state == 0) {
        NSPoint p = screenPoint(NSEvent.mouseLocation);
        pointer.x = pointer.endX = p.x;
        pointer.y = pointer.endY = p.y;
    }
    return pointer;
}
void pero_pick_highlight(pid_t pid, CGWindowID windowID, const double *window, const double *rect) {
    hoverPID = pid;
    hoverID = windowID;
    hoveredWindow = NSMakeRect(window[0],window[1],window[2],window[3]);
    NSPoint point = screenPoint(NSMakePoint(pointer.x, pointer.y));
    for (NSPanel *panel in panels) {
        if (!NSPointInRect(point,panel.frame)) continue;
        NSView *view = panel.contentView;
        NSPoint origin = screenPoint(NSMakePoint(rect[0],rect[1]+rect[3]));
        highlight.frame = [panel convertRectFromScreen:NSMakeRect(origin.x,origin.y,rect[2],rect[3])];
        if (highlight.superview != view) {
            [view addSubview:highlight];
            [view addSubview:hint];
        }
        hint.frame = NSMakeRect((NSWidth(view.bounds)-hint.intrinsicContentSize.width)/2-12,
            NSHeight(view.bounds)-76, hint.intrinsicContentSize.width+24, 23);
        break;
    }
    [NSCursor.crosshairCursor set];
}

// The registration's Rust sender is stable until pero_pick_tray_remove.
typedef void (*PickAction)(void *, int);
@interface PeroPickTray : NSObject
@property NSStatusItem *item;
@property void *sender;
@property PickAction action;
@end
@implementation PeroPickTray
- (void)pick:(NSMenuItem *)item { self.action(self.sender, (int)item.tag); }
@end
static PeroPickTray *tray;
void pero_pick_tray(void *sender, PickAction action, const char *pick, const char *freeze, const char *setup) {
    tray = [PeroPickTray new];
    tray.sender = sender;
    tray.action = action;
    tray.item = [NSStatusBar.systemStatusBar statusItemWithLength:NSSquareStatusItemLength];
    tray.item.button.image = [NSImage imageWithSystemSymbolName:@"viewfinder" accessibilityDescription:@"Pero"];
    tray.item.button.toolTip = @"Pero";
    NSMenu *menu = [[NSMenu alloc] initWithTitle:@"Pero"];
    for (NSString *title in @[[NSString stringWithUTF8String:pick], [NSString stringWithUTF8String:freeze], [NSString stringWithUTF8String:setup]]) {
        NSMenuItem *item = [menu addItemWithTitle:title action:@selector(pick:) keyEquivalent:@""];
        item.target = tray;
        item.tag = menu.numberOfItems - 1;
    }
    tray.item.menu = menu;
}
void pero_pick_tray_remove(void) {
    if (tray) [NSStatusBar.systemStatusBar removeStatusItem:tray.item];
    tray = nil;
}

#if PERO_PICK_PROBE
// Local AppKit events only. Never click an underlying desktop window.
bool pero_probe_selection(double x, double y, bool shift) {
    NSPoint point = screenPoint(NSMakePoint(x,y));
    for (NSPanel *panel in panels) {
        if (!NSPointInRect(point,panel.frame)) continue;
        for (int i=0;i<2;i++) {
            [panel sendEvent:[NSEvent mouseEventWithType:i ? NSEventTypeLeftMouseUp : NSEventTypeLeftMouseDown
                location:[panel convertPointFromScreen:point] modifierFlags:shift ? NSEventModifierFlagShift : 0 timestamp:NSProcessInfo.processInfo.systemUptime
                windowNumber:panel.windowNumber context:nil eventNumber:i clickCount:1 pressure:1]];
        }
        return true;
    }
    return false;
}
void pero_probe_composition(void) {
    NSWindow *win = NSApp.keyWindow;
    dispatch_async(dispatch_get_main_queue(), ^{
        if (!win || NSApp.keyWindow != win) return;
        NSResponder *responder = win.firstResponder;
        if (![responder respondsToSelector:@selector(setMarkedText:selectedRange:replacementRange:)]) return;
        id<NSTextInputClient> input = (id<NSTextInputClient>)responder;
        NSRange current = NSMakeRange(NSNotFound,0);
        [input setMarkedText:@"wen" selectedRange:NSMakeRange(3,0) replacementRange:current];
        if (![input hasMarkedText]) return;
        [input insertText:@"问" replacementRange:current];
        for (int i=0;i<2;i++) {
            [NSApp sendEvent:[NSEvent keyEventWithType:i ? NSEventTypeKeyUp : NSEventTypeKeyDown
                location:NSZeroPoint modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime
                windowNumber:win.windowNumber context:nil characters:@"\r" charactersIgnoringModifiers:@"\r"
                isARepeat:NO keyCode:36]];
        }
    });
}
#endif
