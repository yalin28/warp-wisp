#import <AppKit/AppKit.h>
#import <CoreGraphics/CoreGraphics.h>
#import <QuartzCore/QuartzCore.h>

// Only signed, disposable WispCheck copies created by test_warp_wisp_startup opt in.
// Send events exclusively to this window. Never post to the system event stream.
static NSView<NSTextInputClient> *target;
static NSString *previousSource;
static CFTimeInterval started;
static BOOL awaitingDraw;
static BOOL foreground;
static NSMutableArray<NSNumber *> *samples;

static NSString *file(NSString *name) {
    return [NSProcessInfo.processInfo.environment[@"HOME"] stringByAppendingPathComponent:name];
}

static void finish(NSString *result) {
    if (previousSource) target.inputContext.selectedKeyboardInputSource = previousSource;
    previousSource = nil;
    started = 0;
    target = nil;
    NSDictionary *report = @{
        @"result": result,
        @"samples": samples ?: @[],
        @"foreground": @(foreground),
    };
    [[NSJSONSerialization dataWithJSONObject:report options:0 error:nil]
        writeToFile:file(@"interaction-result") atomically:YES];
}

static void later(int ms, void (^step)(void)) {
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, ms * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
      if (target && (!target.window.isVisible ||
                     (NSApp.active && target.window.isKeyWindow) != foreground)) {
          finish(@"test window visibility or focus changed");
          return;
      }
      step();
    });
}

static void mouse(NSEventType type, CGFloat x) {
    NSEvent *event = [NSEvent mouseEventWithType:type
                                       location:NSMakePoint(x, target.bounds.size.height - 180)
                                  modifierFlags:0
                                      timestamp:NSProcessInfo.processInfo.systemUptime
                                   windowNumber:target.window.windowNumber
                                        context:nil
                                    eventNumber:0
                                     clickCount:1
                                       pressure:1];
    if (type == NSEventTypeLeftMouseDown) [target mouseDown:event];
    if (type == NSEventTypeLeftMouseDragged) [target mouseDragged:event];
    if (type == NSEventTypeLeftMouseUp) [target mouseUp:event];
}

static BOOL draftEndsIn(NSString *text) {
    NSString *content = [target accessibilityValue];
    return [content hasSuffix:text];
}

static void choosePinyin(NSUInteger i) {
    // nihaox, Backspace, Space, wo, Return
    static const CGKeyCode codes[] = {45, 34, 4, 0, 31, 7, 51, 49, 13, 31, 36};
    static NSUInteger beforeDelete;
    if (![target.inputContext.selectedKeyboardInputSource
            isEqualToString:@"com.apple.inputmethod.SCIM.ITABC"]) {
        finish(@"Simplified Pinyin unavailable");
        return;
    }
    if ((i == 6 || i == 7 || i == 10) && !target.hasMarkedText) {
        finish(@"missing Pinyin composition");
        return;
    }
    if (i == 6) beforeDelete = target.markedRange.length;
    if (i == 7 && target.markedRange.length >= beforeDelete) {
        finish(@"Backspace did not shorten the composition");
        return;
    }
    if (i == 7 || i == 10) {
        NSRect anchor = [target firstRectForCharacterRange:target.markedRange actualRange:NULL];
        NSRect bounds = [target.window convertRectToScreen:[target convertRect:target.bounds toView:nil]];
        if (!NSPointInRect(anchor.origin, NSInsetRect(bounds, 1, 1))) {
            finish(@"Pinyin candidate anchor outside the editor window");
            return;
        }
    }
    if (i == 8 && (target.hasMarkedText || !draftEndsIn(@"你好"))) {
        finish(@"Space did not commit the Pinyin candidate");
        return;
    }
    if (i == 11) {
        BOOL kept = !target.hasMarkedText && (draftEndsIn(@"你好wo") || draftEndsIn(@"你好我"));
        finish(kept ? @"ok" : @"Return did not preserve the composed draft");
        return;
    }
    // AppKit's character-based synthetic events bypass Simplified Pinyin composition.
    CGEventRef key = CGEventCreateKeyboardEvent(NULL, codes[i], true);
    if (!key) {
        finish(@"Could not create a Pinyin key event");
        return;
    }
    CGEventSetFlags(key, 0);
    [target keyDown:[NSEvent eventWithCGEvent:key]];
    CFRelease(key);
    later(120, ^{ choosePinyin(i + 1); });
}

static void sample(void) {
    NSUInteger n = samples.count;
    NSString *draft = [@"" stringByPaddingToLength:MIN(n, 12) withString:@"x" startingAtIndex:0];
    if (n && !draftEndsIn(draft)) {
        finish(@"input lost or wrong pane");
        return;
    }
    if (n == 24) {
        mouse(NSEventTypeLeftMouseUp, 576);
        NSString *burst = @"abc012中文xyz";
        for (NSUInteger i = 0; i < burst.length; ++i) {
            [target insertText:[burst substringWithRange:NSMakeRange(i, 1)]
                replacementRange:NSMakeRange(NSNotFound, 0)];
        }
        later(100, ^{
          finish(draftEndsIn([draft stringByAppendingString:burst]) ? @"ok" : @"lost burst input");
        });
        return;
    }
    if (n == 12) mouse(NSEventTypeLeftMouseDown, 480);
    started = CACurrentMediaTime();
    if (n < 12) {
        [target insertText:@"x" replacementRange:NSMakeRange(NSNotFound, 0)];
    } else {
        mouse(NSEventTypeLeftMouseDragged, 480 + 8 * (n - 11));
    }
    if (!awaitingDraw) finish(n < 12 ? @"no edit" : @"no divider movement");
}

bool warp_wisp_check_frame_pending(void) {
    if (!started || awaitingDraw) return false;
    awaitingDraw = YES;
    return true;
}

void warp_wisp_check_frame_drawn(void) {
    [samples addObject:@(llround((CACurrentMediaTime() - started) * 1e6))];
    started = 0;
    awaitingDraw = NO;
    later(50, ^{ sample(); });
}

static void waitForShell(BOOL pinyin) {
    NSFileManager *files = NSFileManager.defaultManager;
    if (![files fileExistsAtPath:file(@"test-ready")] ||
        (!pinyin && ![files fileExistsAtPath:file(@"output-ready")])) {
        later(100, ^{ waitForShell(pinyin); });
        return;
    }
    NSWindow *window = NSApp.keyWindow ?: NSApp.windows.firstObject;
    foreground = NSApp.active && window.isKeyWindow;
    target = (id)window.contentView;
    if (![target respondsToSelector:@selector(keyDownImpl:)]) {
        finish(@"unexpected window");
        return;
    }
    if (pinyin) {
        if (!foreground) {
            finish(@"Pinyin requires an active window");
            return;
        }
        previousSource = target.inputContext.selectedKeyboardInputSource;
        if (!previousSource) {
            finish(@"no active input source");
            return;
        }
        target.inputContext.selectedKeyboardInputSource = @"com.apple.inputmethod.SCIM.ITABC";
        later(500, ^{ choosePinyin(0); });
    } else {
        samples = [NSMutableArray array];
        [target.window setContentSize:NSMakeSize(960, 640)];
        later(1200, ^{
          if (!NSEqualSizes(target.bounds.size, NSMakeSize(960, 640))) {
              finish(@"unexpected content size");
              return;
          }
          mouse(NSEventTypeLeftMouseDown, 180);
          mouse(NSEventTypeLeftMouseUp, 180);
          later(300, ^{ sample(); });
        });
    }
}

void warp_wisp_start_check(void) {
    NSBundle *bundle = NSBundle.mainBundle;
    if (![bundle.bundleIdentifier hasPrefix:@"io.github.yalin28.WispCheck"] ||
        ![bundle.bundlePath isEqualToString:file(@"WarpWisp.app")]) return;
    NSString *kind = [bundle objectForInfoDictionaryKey:@"WarpWispInteractionCheck"];
    if (![kind isEqualToString:@"frames"] && ![kind isEqualToString:@"pinyin"]) return;
    later(250, ^{ waitForShell([kind isEqualToString:@"pinyin"]); });
}
