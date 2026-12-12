#import <AppKit/AppKit.h>
#import <pthread.h>

// A named pointer drawn above other apps. It ignores mouse events and is
// excluded from screen capture, so the real cursor stays where the person left it.
// AppKit only allows the window on the process main thread.

static NSPanel *overlay_panel;
static NSTimer *overlay_hide;

@interface PeroCursorView : NSView
@property(copy) NSString *label;
@end

@implementation PeroCursorView
- (BOOL)isFlipped { return YES; }
- (void)drawRect:(NSRect)dirty {
    (void)dirty;
    NSBezierPath *arrow = [NSBezierPath bezierPath];
    [arrow moveToPoint:NSMakePoint(3, 2)];
    [arrow lineToPoint:NSMakePoint(3, 18)];
    [arrow lineToPoint:NSMakePoint(8, 14)];
    [arrow lineToPoint:NSMakePoint(13, 22)];
    [arrow lineToPoint:NSMakePoint(16, 20)];
    [arrow lineToPoint:NSMakePoint(11, 12)];
    [arrow lineToPoint:NSMakePoint(17, 12)];
    [arrow closePath];
    [[NSColor colorWithCalibratedRed:0.16 green:0.45 blue:0.95 alpha:1] setFill];
    [arrow fill];
    NSString *label = self.label.length ? self.label : @"Pero";
    NSDictionary *attrs = @{
        NSFontAttributeName: [NSFont systemFontOfSize:12 weight:NSFontWeightSemibold],
        NSForegroundColorAttributeName: NSColor.whiteColor,
    };
    NSSize size = [label sizeWithAttributes:attrs];
    NSRect pill = NSMakeRect(20, 2, size.width + 12, 18);
    [[NSColor colorWithCalibratedRed:0.16 green:0.45 blue:0.95 alpha:0.94] setFill];
    [[NSBezierPath bezierPathWithRoundedRect:pill xRadius:8 yRadius:8] fill];
    [label drawAtPoint:NSMakePoint(NSMinX(pill) + 6, 3) withAttributes:attrs];
}
@end

static void prepare_app(void) {
    static dispatch_once_t once;
    dispatch_once(&once, ^{
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
    });
}

static void on_main(void (^block)(void)) {
    // NSThread does not report the main thread until AppKit has started, so a
    // dispatch to the main queue from that thread would wait on itself.
    if (pthread_main_np()) {
        prepare_app();
        block();
        return;
    }
    dispatch_sync(dispatch_get_main_queue(), ^{
        prepare_app();
        block();
    });
}

static NSPoint cocoa_point(double quartz_x, double quartz_y) {
    NSScreen *primary = NSScreen.screens.firstObject;
    return NSMakePoint(quartz_x, NSMaxY(primary.frame) - quartz_y);
}

void pero_cursor_show(double x, double y, const char *label) {
    if (NSScreen.screens.count == 0) return;
    NSString *name = label ? [NSString stringWithUTF8String:label] : @"Pero";
    if (name == nil) name = @"Pero";
    on_main(^{
        @autoreleasepool {
            if (overlay_panel == nil) {
                overlay_panel = [[NSPanel alloc] initWithContentRect:NSMakeRect(0, 0, 120, 28)
                                                            styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
                                                              backing:NSBackingStoreBuffered
                                                                defer:NO];
                overlay_panel.level = NSStatusWindowLevel;
                overlay_panel.ignoresMouseEvents = YES;
                overlay_panel.opaque = NO;
                overlay_panel.backgroundColor = NSColor.clearColor;
                overlay_panel.hasShadow = NO;
                overlay_panel.sharingType = NSWindowSharingNone;
                overlay_panel.hidesOnDeactivate = NO;
                overlay_panel.collectionBehavior = NSWindowCollectionBehaviorCanJoinAllSpaces
                    | NSWindowCollectionBehaviorStationary
                    | NSWindowCollectionBehaviorFullScreenAuxiliary
                    | NSWindowCollectionBehaviorIgnoresCycle;
                overlay_panel.contentView = [[PeroCursorView alloc] initWithFrame:NSMakeRect(0, 0, 120, 28)];
            }
            PeroCursorView *view = (PeroCursorView *)overlay_panel.contentView;
            view.label = name;
            NSPoint tip = cocoa_point(x, y);
            [overlay_panel setFrameOrigin:NSMakePoint(tip.x, tip.y - overlay_panel.frame.size.height)];
            [view setNeedsDisplay:YES];
            [overlay_panel orderFrontRegardless];
            [overlay_hide invalidate];
            overlay_hide = [NSTimer scheduledTimerWithTimeInterval:1.5 repeats:NO block:^(NSTimer *timer) {
                (void)timer;
                [overlay_panel orderOut:nil];
            }];
        }
    });
}

int pero_cursor_is_visible(void) {
    if (NSScreen.screens.count == 0) return 0;
    __block int visible = 0;
    on_main(^{
        visible = overlay_panel != nil && overlay_panel.isVisible;
    });
    return visible;
}

void pero_cursor_hide(void) {
    on_main(^{
        [overlay_hide invalidate];
        overlay_hide = nil;
        [overlay_panel orderOut:nil];
    });
}

void pero_cursor_pump(double seconds) {
    prepare_app();
    CFRunLoopRunInMode(kCFRunLoopDefaultMode, seconds, false);
}
