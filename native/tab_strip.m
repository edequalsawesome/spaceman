#import <AppKit/AppKit.h>
#import <QuartzCore/QuartzCore.h>
#include <string.h>

@interface SpacemanTabIcon : NSImageView
@property(nonatomic, copy) NSString *positionLabel;
- (void)markSelected:(BOOL)selected;
@end

@implementation SpacemanTabIcon
- (void)markSelected:(BOOL)selected {
    self.layer.backgroundColor = selected ? NSColor.controlAccentColor.CGColor : NULL;
    self.layer.borderWidth = selected ? 2 : 0;
    self.layer.borderColor = NSColor.whiteColor.CGColor;
    self.accessibilityLabel = selected ? [self.positionLabel stringByAppendingString:@", selected"] : self.positionLabel;
}
@end

// Called on the agent's main thread. The read-only rail never takes focus or intercepts clicks.
void spaceman_tab_strip(int x, int y, int width, const int *pids, size_t count, size_t active, uint32_t focusedWindow) {
    static NSPanel *panel;
    static NSData *previous;
    static size_t selection;
    static uint32_t previousWindow;
    static NSTimer *dismiss;
    if (!count || width <= 0 || !NSScreen.screens.count) {
        [dismiss invalidate];
        dismiss = nil;
        previous = nil;
        [panel orderOut:nil];
        return;
    }
    if (!panel) {
        panel = [[NSPanel alloc] initWithContentRect:NSZeroRect
            styleMask:NSWindowStyleMaskBorderless | NSWindowStyleMaskNonactivatingPanel
            backing:NSBackingStoreBuffered defer:NO];
        panel.opaque = NO;
        panel.backgroundColor = NSColor.clearColor;
        panel.ignoresMouseEvents = YES;
        panel.hidesOnDeactivate = NO;
        panel.level = NSFloatingWindowLevel;
        panel.collectionBehavior = NSWindowCollectionBehaviorMoveToActiveSpace |
            NSWindowCollectionBehaviorIgnoresCycle;
        panel.contentView.wantsLayer = YES;
        panel.contentView.layer.backgroundColor = [NSColor colorWithWhite:0.1 alpha:0.92].CGColor;
        panel.contentView.layer.cornerRadius = 6;
    }
    CGFloat cell = MIN(26.0, (CGFloat)width / count);
    NSRect rect = NSMakeRect(x + (width - cell * count) / 2,
        NSMaxY(NSScreen.screens.firstObject.frame) - y - 26, cell * count, 26);
    BOOL resized = NSWidth(panel.frame) != NSWidth(rect);
    BOOL moved = !NSEqualPoints(panel.frame.origin, rect.origin);
    if (!NSEqualRects(panel.frame, rect)) [panel setFrame:rect display:YES];
    size_t bytes = count * sizeof(*pids);
    BOOL membershipChanged = previous.length != bytes || memcmp(previous.bytes, pids, bytes) != 0;
    BOOL selectionChanged = active != selection;
    if (membershipChanged) {
        previous = [NSData dataWithBytes:pids length:bytes];
        for (NSView *view in panel.contentView.subviews.copy) [view removeFromSuperview];
        for (size_t i = 0; i < count; i++) {
            NSRunningApplication *app = [NSRunningApplication runningApplicationWithProcessIdentifier:pids[i]];
            SpacemanTabIcon *icon = [[SpacemanTabIcon alloc] initWithFrame:NSMakeRect(i * cell, 2, cell, 22)];
            icon.image = app.icon ?: [NSImage imageNamed:NSImageNameApplicationIcon];
            icon.imageScaling = NSImageScaleProportionallyDown;
            icon.wantsLayer = YES;
            icon.layer.cornerRadius = 4;
            icon.positionLabel = [NSString stringWithFormat:@"%@, tab %zu of %zu",
                app.localizedName ?: @"Window", i + 1, count];
            [icon markSelected:i == active];
            [panel.contentView addSubview:icon];
        }
    } else {
        NSArray<SpacemanTabIcon *> *icons = (NSArray<SpacemanTabIcon *> *)panel.contentView.subviews;
        if (resized) {
            for (size_t i = 0; i < count; i++) icons[i].frame = NSMakeRect(i * cell, 2, cell, 22);
        }
        if (selectionChanged) {
            [icons[selection] markSelected:NO];
            [icons[active] markSelected:YES];
        }
    }
    BOOL focusChanged = previousWindow != focusedWindow;
    previousWindow = focusedWindow;
    selection = active;
    if (moved || resized || membershipChanged || selectionChanged || focusChanged) {
        if (!panel.visible) [panel orderFrontRegardless];
        [dismiss invalidate];
        dismiss = [NSTimer timerWithTimeInterval:3.0 repeats:NO block:^(NSTimer *__unused timer) {
            [panel orderOut:nil];
        }];
        [NSRunLoop.mainRunLoop addTimer:dismiss forMode:NSRunLoopCommonModes];
    }
}

void spaceman_tab_announce(const char *text) {
    NSString *announcement = [NSString stringWithUTF8String:text];
    NSAccessibilityPostNotificationWithUserInfo(NSApp, NSAccessibilityAnnouncementRequestedNotification,
        @{NSAccessibilityAnnouncementKey: announcement,
          NSAccessibilityPriorityKey: @(NSAccessibilityPriorityMedium)});
}
