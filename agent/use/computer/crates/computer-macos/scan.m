#import <ApplicationServices/ApplicationServices.h>
#import <Foundation/Foundation.h>

// Read all safety-relevant properties of an unprojected node in one AX IPC.
// Unexpected replies fall back to the ordinary typed reader.
bool pero_ax_branch(AXUIElementRef node, char *role, char *subrole,
                    AXUIElementRef *children, size_t capacity, size_t *count) {
    @autoreleasepool {
        NSArray *keys = @[@"AXRole", @"AXSubrole", @"AXChildren", @"AXVisibleChildren",
                          @"AXRows", @"AXContents"];
        CFArrayRef raw = NULL;
        if (AXUIElementCopyMultipleAttributeValues(node, (__bridge CFArrayRef)keys,
                0, &raw) != kAXErrorSuccess || !raw) return false;
        NSArray *values = CFBridgingRelease(raw);
        if (values.count != keys.count) return false;
        size_t n = 0;
        for (NSUInteger i = 0; i < keys.count; i++) {
            CFTypeRef v = (__bridge CFTypeRef)values[i];
            if (CFGetTypeID(v) == AXValueGetTypeID()) {
                AXError error;
                if (AXValueGetType(v) != kAXValueAXErrorType ||
                    !AXValueGetValue(v, kAXValueAXErrorType, &error) ||
                    (error != kAXErrorAttributeUnsupported && error != kAXErrorNoValue)) return false;
                continue;
            }
            if (i < 2) {
                if (CFGetTypeID(v) != CFStringGetTypeID() ||
                    !CFStringGetCString(v, i == 0 ? role : subrole, 128, kCFStringEncodingUTF8)) return false;
            } else {
                if (CFGetTypeID(v) != CFArrayGetTypeID()) return false;
                CFIndex length = CFArrayGetCount(v);
                if (length > capacity - n) return false;
                for (CFIndex j = 0; j < length; j++) {
                    CFTypeRef item = CFArrayGetValueAtIndex(v, j);
                    if (CFGetTypeID(item) != AXUIElementGetTypeID()) return false;
                    children[n++] = item;
                }
            }
        }
        if (!role[0]) return false;
        for (size_t i = 0; i < n; i++) CFRetain(children[i]);
        *count = n;
        return true;
    }
}
