#import <AppKit/AppKit.h>
#import <pthread.h>

// A named pointer drawn above other apps. It ignores mouse events and is
// excluded from screen capture, so the real cursor stays where the person left it.

static CFRunLoopRef overlay_loop;
static dispatch_semaphore_t overlay_ready;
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

static void *overlay_thread(void *unused) {
    (void)unused;
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyAccessory];
        overlay_loop = CFRunLoopGetCurrent();
        CFRetain(overlay_loop);
        dispatch_semaphore_signal(overlay_ready);
        CFRunLoopRun();
    }
    return NULL;
}

static void ensure_overlay(void) {
    static dispatch_once_t once;
    dispatch_once(&once, ^{
        overlay_ready = dispatch_semaphore_create(0);
        pthread_t thread;
        pthread_create(&thread, NULL, overlay_thread, NULL);
        pthread_detach(thread);
        dispatch_semaphore_wait(overlay_ready, DISPATCH_TIME_FOREVER);
    });
}

static NSPoint cocoa_point(double quartz_x, double quartz_y) {
    NSScreen *primary = NSScreen.screens.firstObject;
    return NSMakePoint(quartz_x, NSMaxY(primary.frame) - quartz_y);
}

void pero_cursor_show(double x, double y, const char *label) {
    if (NSScreen.screens.count == 0) return;
    ensure_overlay();
    NSString *name = label ? [NSString stringWithUTF8String:label] : @"Pero";
    if (name == nil) name = @"Pero";
    CFRunLoopPerformBlock(overlay_loop, kCFRunLoopCommonModes, ^{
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
    CFRunLoopWakeUp(overlay_loop);
}

void pero_cursor_hide(void) {
    if (overlay_loop == NULL) return;
    CFRunLoopPerformBlock(overlay_loop, kCFRunLoopCommonModes, ^{
        [overlay_hide invalidate];
        overlay_hide = nil;
        [overlay_panel orderOut:nil];
    });
    CFRunLoopWakeUp(overlay_loop);
}
