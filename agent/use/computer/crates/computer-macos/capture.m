// Capture only the already selected window. No process, file or display fallback.
#import <Foundation/Foundation.h>
#import <ScreenCaptureKit/ScreenCaptureKit.h>
#import <ImageIO/ImageIO.h>
#import <CoreGraphics/CoreGraphics.h>
#import <Vision/Vision.h>
#include <math.h>

static const uint32_t kCanvasWidth = 1280;
static const uint32_t kCanvasHeight = 800;

bool pero_modern_capture(void) {
    return NSProcessInfo.processInfo.operatingSystemVersion.majorVersion >= 14;
}

static NSData *recognize_window_text(NSData *jpeg, bool *succeeded) {
    VNImageRequestHandler *handler = [[VNImageRequestHandler alloc] initWithData:jpeg options:@{}];
    VNRecognizeTextRequest *request = [VNRecognizeTextRequest new];
    request.recognitionLevel = VNRequestTextRecognitionLevelAccurate;
    request.automaticallyDetectsLanguage = YES;
    request.minimumTextHeight = 0.012f;
    NSArray<NSString *> *supported = [request supportedRecognitionLanguagesAndReturnError:NULL];
    NSMutableArray<NSString *> *languages = [NSMutableArray new];
    for (NSString *language in @[@"zh-Hans", @"zh-Hant", @"en-US"]) {
        if ([supported containsObject:language]) [languages addObject:language];
    }
    if (languages.count) request.recognitionLanguages = languages;
    if (![handler performRequests:@[request] error:NULL]) return nil;
    *succeeded = true;
    NSMutableArray<NSString *> *lines = [NSMutableArray new];
    for (VNRecognizedTextObservation *line in request.results) {
        NSString *text = [line topCandidates:1].firstObject.string;
        if (text.length) [lines addObject:text];
        if (lines.count == 96) break;
    }
    return lines.count ? [[lines componentsJoinedByString:@"\n"] dataUsingEncoding:NSUTF8StringEncoding] : nil;
}

// The runtime owns the worker and can retrieve Vision's result after a timeout.
CFDataRef pero_recognize_window_text(const uint8_t *bytes, size_t length, bool *succeeded) {
    @autoreleasepool {
        NSData *jpeg = [NSData dataWithBytes:bytes length:length];
        return CFBridgingRetain(recognize_window_text(jpeg, succeeded));
    }
}

// Draw the source into the fixed 1280×800 model canvas. The content rect is the
// only area that maps back to the window; the rest is padding.
static NSData *letterbox_canvas(CGImageRef source, double omitLeft, uint32_t *width, uint32_t *height,
    uint32_t *contentX, uint32_t *contentY, uint32_t *contentW, uint32_t *contentH) {
    size_t srcW = CGImageGetWidth(source);
    size_t srcH = CGImageGetHeight(source);
    if (srcW == 0 || srcH == 0) return nil;
    double scale = MIN((double)kCanvasWidth / (double)srcW, (double)kCanvasHeight / (double)srcH);
    uint32_t fittedW = (uint32_t)llround((double)srcW * scale);
    uint32_t fittedH = (uint32_t)llround((double)srcH * scale);
    if (fittedW < 1) fittedW = 1;
    if (fittedH < 1) fittedH = 1;
    if (fittedW > kCanvasWidth) fittedW = kCanvasWidth;
    if (fittedH > kCanvasHeight) fittedH = kCanvasHeight;
    uint32_t originX = (kCanvasWidth - fittedW) / 2;
    uint32_t originY = (kCanvasHeight - fittedH) / 2;
    CGColorSpaceRef space = CGColorSpaceCreateDeviceRGB();
    CGContextRef context = CGBitmapContextCreate(NULL, kCanvasWidth, kCanvasHeight, 8, kCanvasWidth * 4, space,
        kCGImageAlphaPremultipliedLast | kCGBitmapByteOrder32Big);
    CGColorSpaceRelease(space);
    if (!context) return nil;
    CGContextSetRGBFillColor(context, 0.93, 0.93, 0.93, 1);
    CGContextFillRect(context, CGRectMake(0, 0, kCanvasWidth, kCanvasHeight));
    // A centered rect has the same origin in top-left and bottom-left coordinates.
    // Never draw the inaccessible sidebar into the JPEG, even before OCR.
    if (omitLeft > 0) {
        double edge = ceil(fittedW * omitLeft) + 2;
        CGContextClipToRect(context, CGRectMake(originX + edge, originY, MAX(0, fittedW - edge), fittedH));
    }
    CGContextDrawImage(context, CGRectMake(originX, originY, fittedW, fittedH), source);
    CGImageRef canvas = CGBitmapContextCreateImage(context);
    CGContextRelease(context);
    if (!canvas) return nil;
    NSMutableData *bytes = [NSMutableData data];
    CGImageDestinationRef destination = CGImageDestinationCreateWithData((__bridge CFMutableDataRef)bytes, CFSTR("public.jpeg"), 1, NULL);
    BOOL wrote = NO;
    if (destination) {
        CGImageDestinationAddImage(destination, canvas, (__bridge CFDictionaryRef)@{(__bridge NSString *)kCGImageDestinationLossyCompressionQuality: @0.8});
        wrote = CGImageDestinationFinalize(destination);
        CFRelease(destination);
    }
    CGImageRelease(canvas);
    if (!wrote || !bytes.length) return nil;
    *width = kCanvasWidth;
    *height = kCanvasHeight;
    *contentX = originX;
    *contentY = originY;
    *contentW = fittedW;
    *contentH = fittedH;
    return bytes;
}

CFDataRef pero_letterbox_jpeg(const uint8_t *bytes, size_t length, uint32_t *width, uint32_t *height,
    uint32_t *contentX, uint32_t *contentY, uint32_t *contentW, uint32_t *contentH) {
    @autoreleasepool {
        if (!bytes || length == 0) return NULL;
        NSData *input = [NSData dataWithBytes:bytes length:length];
        CGImageSourceRef source = CGImageSourceCreateWithData((__bridge CFDataRef)input, NULL);
        if (!source) return NULL;
        CGImageRef image = CGImageSourceCreateImageAtIndex(source, 0, NULL);
        CFRelease(source);
        if (!image) return NULL;
        NSData *canvas = letterbox_canvas(image, 0, width, height, contentX, contentY, contentW, contentH);
        CGImageRelease(image);
        return canvas ? CFBridgingRetain(canvas) : NULL;
    }
}

// Returns a retained CFData owned by the Rust caller. Completion blocks retain
// their own state, so a timed-out capture can finish without touching caller memory.
CFDataRef pero_capture_window(uint32_t windowID, uint32_t maxPixels, double omitLeft, uint32_t *width, uint32_t *height,
    uint32_t *contentX, uint32_t *contentY, uint32_t *contentW, uint32_t *contentH) API_AVAILABLE(macos(14.0));
CFDataRef pero_capture_window(uint32_t windowID, uint32_t maxPixels, double omitLeft, uint32_t *width, uint32_t *height,
    uint32_t *contentX, uint32_t *contentY, uint32_t *contentW, uint32_t *contentH) {
    if (contentX) *contentX = 0;
    if (contentY) *contentY = 0;
    if (contentW) *contentW = 0;
    if (contentH) *contentH = 0;
    if (windowID == 0 || maxPixels == 0 || !contentX || !contentY || !contentW || !contentH) return NULL;
        @autoreleasepool {
            dispatch_semaphore_t done = dispatch_semaphore_create(0);
            __block NSData *result = nil;
            __block uint32_t imageWidth = 0, imageHeight = 0;
            __block uint32_t originX = 0, originY = 0, fittedW = 0, fittedH = 0;
            [SCShareableContent getShareableContentExcludingDesktopWindows:YES onScreenWindowsOnly:YES
                completionHandler:^(SCShareableContent *content, NSError *error) {
                    if (error) { dispatch_semaphore_signal(done); return; }
                    SCWindow *selected = nil;
                    for (SCWindow *window in content.windows) if (window.windowID == windowID) { selected = window; break; }
                    if (!selected || selected.frame.size.width <= 0 || selected.frame.size.height <= 0) {
                        dispatch_semaphore_signal(done); return;
                    }
                    SCContentFilter *filter = [[SCContentFilter alloc] initWithDesktopIndependentWindow:selected];
                    SCStreamConfiguration *config = [SCStreamConfiguration new];
                    // The desktop may show a Stage Manager thumbnail; capture the filter's logical content.
                    CGSize size = filter.contentRect.size;
                    if (size.width <= 0 || size.height <= 0) { dispatch_semaphore_signal(done); return; }
                    double scale = MIN(filter.pointPixelScale, (double)maxPixels / MAX(size.width, size.height));
                    config.width = MAX(1, llround(size.width * scale));
                    config.height = MAX(1, llround(size.height * scale));
                    config.showsCursor = NO;
                    config.ignoreShadowsSingleWindow = YES;
                    config.scalesToFit = YES;
                    [SCScreenshotManager captureImageWithFilter:filter configuration:config
                        completionHandler:^(CGImageRef image, NSError *captureError) {
                            if (image && !captureError) {
                                uint32_t canvasW = 0, canvasH = 0, fittedX = 0, fittedY = 0, fittedWidth = 0, fittedHeight = 0;
                                NSData *canvas = letterbox_canvas(image, omitLeft, &canvasW, &canvasH, &fittedX, &fittedY, &fittedWidth, &fittedHeight);
                                if (canvas) {
                                    result = canvas;
                                    imageWidth = canvasW;
                                    imageHeight = canvasH;
                                    originX = fittedX;
                                    originY = fittedY;
                                    fittedW = fittedWidth;
                                    fittedH = fittedHeight;
                                }
                            }
                            dispatch_semaphore_signal(done);
                        }];
                }];
            if (dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 10 * NSEC_PER_SEC)) != 0) return NULL;
            if (!result.length || !imageWidth || !imageHeight) return NULL;
            *width = imageWidth; *height = imageHeight;
            *contentX = originX; *contentY = originY; *contentW = fittedW; *contentH = fittedH;
            return CFBridgingRetain(result);
        }
}

#import <AppKit/AppKit.h>
typedef struct {
    double x, y, width, height;
    uint64_t identifier;
} PeroBadge;

// Work on a private bitmap, never on the application's windows or the OCR input.
CFDataRef pero_numbered_jpeg(const uint8_t *bytes, size_t length, const PeroBadge *marks, size_t count) {
    @autoreleasepool {
        NSBitmapImageRep *source = [NSBitmapImageRep imageRepWithData:[NSData dataWithBytes:bytes length:length]];
        if (!source) return NULL;
        NSInteger w = source.pixelsWide, h = source.pixelsHigh;
        NSBitmapImageRep *bitmap = [[NSBitmapImageRep alloc] initWithBitmapDataPlanes:NULL
            pixelsWide:w pixelsHigh:h bitsPerSample:8 samplesPerPixel:4 hasAlpha:YES
            isPlanar:NO colorSpaceName:NSDeviceRGBColorSpace bytesPerRow:0 bitsPerPixel:0];
        NSGraphicsContext *context = [NSGraphicsContext graphicsContextWithBitmapImageRep:bitmap];
        if (!context) return NULL;
        [NSGraphicsContext saveGraphicsState];
        NSGraphicsContext.currentContext = context;
        NSRect canvas = NSMakeRect(0, 0, w, h);
        CGContextDrawImage(context.CGContext, canvas, source.CGImage);
        NSColor *blue = [NSColor colorWithSRGBRed:0.02 green:0.29 blue:0.82 alpha:1];
        NSDictionary *style = @{
            NSFontAttributeName: [NSFont monospacedDigitSystemFontOfSize:12 weight:NSFontWeightBold],
            NSForegroundColorAttributeName: NSColor.whiteColor
        };
        NSMutableArray<NSValue *> *occupied = [NSMutableArray array];
        for (size_t i = 0; i < count; i++) {
            PeroBadge mark = marks[i];
            NSRect box = NSMakeRect(mark.x, h - mark.y - mark.height, mark.width, mark.height);
            NSString *label = [NSString stringWithFormat:@"%llu", mark.identifier];
            NSSize text = [label sizeWithAttributes:style];
            CGFloat width = ceil(text.width) + 10, height = 18;
            CGFloat left = NSMinX(box), right = NSMaxX(box) - width;
            CGFloat top = NSMaxY(box), bottom = NSMinY(box);
            CGFloat center = NSMidX(box) - width/2;
            // Large cells have space inside. Thin rows keep their title visible
            // by using the right edge. Compact toolbar controls use the margin.
            BOOL roomy = mark.height >= 48 && mark.width >= width + 12;
            BOOL row = mark.width >= 2.5 * width;
            BOOL wide = row && mark.width > 120 && (mark.height < 15 || mark.height > 27);
            NSRect choices[] = {
                NSMakeRect(roomy ? left + 4 : wide ? right : row ? right - 2 : center,
                    roomy ? top - height - 4 : wide ? bottom - height : row ? NSMidY(box) - height/2 : top, width, height),
                NSMakeRect(center, bottom - height, width, height),
                NSMakeRect(right, top, width, height),
                NSMakeRect(left, bottom - height, width, height)
            };
            NSRect badge = NSZeroRect;
            for (int j = 0; j < 4; j++) {
                NSRect r = NSIntegralRect(choices[j]);
                if (!NSContainsRect(canvas, r) || !NSIntersectsRect(NSInsetRect(box, -1, -1), r)) continue;
                BOOL overlaps = NO;
                for (NSValue *other in occupied) {
                    if (NSIntersectsRect(NSInsetRect(r, -1, -1), other.rectValue)) { overlaps = YES; break; }
                }
                if (!overlaps) { badge = r; break; }
            }
            if (NSIsEmptyRect(badge)) continue;
            [occupied addObject:[NSValue valueWithRect:badge]];
            NSBezierPath *edge = [NSBezierPath bezierPathWithRoundedRect:NSInsetRect(box, 1, 1) xRadius:4 yRadius:4];
            [[blue colorWithAlphaComponent:0.65] setStroke];
            edge.lineWidth = 1.25;
            [edge stroke];
            NSBezierPath *pill = [NSBezierPath bezierPathWithRoundedRect:badge xRadius:5 yRadius:5];
            [blue setFill];
            [pill fill];
            [NSColor.whiteColor setStroke];
            [pill stroke];
            [label drawAtPoint:NSMakePoint(NSMidX(badge) - text.width/2, NSMidY(badge) - text.height/2)
                withAttributes:style];
        }
        [NSGraphicsContext restoreGraphicsState];
        return CFBridgingRetain([bitmap representationUsingType:NSBitmapImageFileTypeJPEG
            properties:@{NSImageCompressionFactor:@0.94}]);
    }
}
