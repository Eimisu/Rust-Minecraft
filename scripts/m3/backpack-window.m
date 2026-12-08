#import <AppKit/AppKit.h>
#import <OpenGL/gl3.h>
#import <objc/runtime.h>

static IMP original_flush;
static BOOL capture_next_frame;
static const char *capture_path;

static void flush_buffer(id context, SEL selector) {
    if (capture_next_frame) {
        capture_next_frame = NO;
        const char *path = capture_path ?: getenv("BACKPACK_QA_FRAME");
        GLint viewport[4];
        glGetIntegerv(GL_VIEWPORT, viewport);
        int width = viewport[2], height = viewport[3];
        size_t stride = (size_t)width * 3;
        unsigned char *pixels = malloc((size_t)height * stride);
        if (pixels && path && width > 0 && height > 0) {
            GLint alignment;
            glGetIntegerv(GL_PACK_ALIGNMENT, &alignment);
            glPixelStorei(GL_PACK_ALIGNMENT, 1);
            glReadPixels(0, 0, width, height, GL_RGB, GL_UNSIGNED_BYTE, pixels);
            glPixelStorei(GL_PACK_ALIGNMENT, alignment);
            FILE *out = fopen(path, "wb");
            if (out) {
                fprintf(out, "P6\n%d %d\n255\n", width, height);
                for (int y = height - 1; y >= 0; --y) fwrite(pixels + y * stride, 1, stride, out);
                fclose(out);
            }
        }
        free(pixels);
    }
    ((void (*)(id, SEL))original_flush)(context, selector);
}

static void key_event(NSView *view, unsigned short code, NSString *characters, BOOL down) {
    NSEvent *event = [NSEvent keyEventWithType:down ? NSEventTypeKeyDown : NSEventTypeKeyUp location:NSZeroPoint
        modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:view.window.windowNumber
        context:nil characters:characters charactersIgnoringModifiers:characters isARepeat:NO keyCode:code];
    if (down) [view keyDown:event];
    else [view keyUp:event];
}

static void key(NSView *view, unsigned short code, NSString *characters) {
    key_event(view, code, characters, YES);
    key_event(view, code, characters, NO);
}

static void command_text(NSView *view, NSString *command) {
    for (NSUInteger i = 0; i < command.length; i++) {
        key(view, 0, [command substringWithRange:NSMakeRange(i, 1)]);
    }
    key(view, 36, @"\r");
}

static void shift(NSView *view, BOOL down) {
    NSEvent *event = [NSEvent keyEventWithType:NSEventTypeFlagsChanged location:NSZeroPoint
        modifierFlags:down ? (NSEventModifierFlagShift | 2) : 0
        timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:view.window.windowNumber
        context:nil characters:@"" charactersIgnoringModifiers:@"" isARepeat:NO keyCode:56];
    [view flagsChanged:event];
}

static void middle(NSView *view, BOOL down) {
    NSPoint point = NSMakePoint(NSMidX(view.bounds), NSMidY(view.bounds));
    CGEventRef native = CGEventCreateMouseEvent(NULL,
        down ? kCGEventOtherMouseDown : kCGEventOtherMouseUp, point, kCGMouseButtonCenter);
    if (!native) return;
    NSEvent *event = [NSEvent eventWithCGEvent:native];
    if (down) [view otherMouseDown:event];
    else [view otherMouseUp:event];
    CFRelease(native);
}

static void mouse_button(NSView *view, CGFloat x, CGFloat y, NSEventType type) {
    NSPoint point = NSMakePoint(x, view.bounds.size.height - y);
    NSEvent *event = [NSEvent mouseEventWithType:type location:point
        modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:view.window.windowNumber
        context:nil eventNumber:0 clickCount:1 pressure:1];
    if (type == NSEventTypeLeftMouseDown) [view mouseDown:event];
    else if (type == NSEventTypeLeftMouseUp) [view mouseUp:event];
    else if (type == NSEventTypeRightMouseDown) [view rightMouseDown:event];
    else [view rightMouseUp:event];
}

static void mouse(NSView *view, CGFloat x, CGFloat y, int click) {
    NSPoint point = NSMakePoint(x, view.bounds.size.height - y);
    NSEvent *move = [NSEvent mouseEventWithType:NSEventTypeMouseMoved location:point
        modifierFlags:0 timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:view.window.windowNumber
        context:nil eventNumber:0 clickCount:0 pressure:0];
    [view mouseMoved:move];
    if (!click) return;
    BOOL right = click == 2;
    mouse_button(view, x, y, right ? NSEventTypeRightMouseDown : NSEventTypeLeftMouseDown);
    mouse_button(view, x, y, right ? NSEventTypeRightMouseUp : NSEventTypeLeftMouseUp);
}

static void step(int index, const char *mode) {
    NSWindow *window = NSApp.keyWindow ?: NSApp.windows.firstObject;
    NSView *view = window.contentView;
    if (!view) {
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 150 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ step(index, mode); });
        return;
    }
    CGFloat width = ceil(view.bounds.size.width / 2);
    CGFloat height = ceil(view.bounds.size.height / 2);
    CGFloat center = floor(width / 2);
    BOOL drink = strncmp(mode, "milk-drink-", 11) == 0;
    BOOL effect = strncmp(mode, "effect-", 7) == 0;
    BOOL bottle = strncmp(mode, "water-bottle-", 13) == 0;
    BOOL brewing = strncmp(mode, "brewing-", 8) == 0;
    BOOL cane = strncmp(mode, "sugar-cane-", 11) == 0;
    BOOL fermented = strncmp(mode, "fermented-eye-", 14) == 0;
    BOOL spider = strncmp(mode, "spider-", 7) == 0;
    BOOL blaze = strncmp(mode, "blaze-", 6) == 0;
    BOOL flint = strncmp(mode, "flint-", 6) == 0;
    BOOL lava = strncmp(mode, "lava-", 5) == 0;
    BOOL diamond = strncmp(mode, "diamond-", 8) == 0;
    BOOL portal = strncmp(mode, "portal-", 7) == 0;
    BOOL netherTravel = strncmp(mode, "nether-travel-", 14) == 0;
    BOOL netherWart = strncmp(mode, "nether-wart-", 12) == 0;
    BOOL extension = strstr(mode, "-extension") != NULL;
    if (strncmp(mode, "world-mode-", 11) == 0) {
        BOOL reopen = strstr(mode, "-reopen") != NULL;
        BOOL creative = strstr(mode, "-creative") != NULL;
        BOOL cancel = strstr(mode, "-cancel") != NULL;
        switch (index) {
            case 0:
                [NSApp activateIgnoringOtherApps:YES];
                [window makeKeyAndOrderFront:nil];
                mouse(view, center * 2, (floor(height / 4) + 58) * 2, YES);
                break;
            case 1:
                if (reopen) mouse(view, center * 2, 130, YES);
                else if (creative || cancel) mouse(view, (center + 80) * 2, (height - 18) * 2, YES);
                break;
            case 2:
                capture_path = getenv("BACKPACK_QA_REST_FRAME");
                capture_next_frame = YES;
                break;
            case 3:
                if (cancel) mouse(view, (center - 80) * 2, (height - 18) * 2, YES);
                else mouse(view, (center + (reopen ? -80 : 80)) * 2, (height - 42) * 2, YES);
                break;
            case 4:
                if (!cancel && !reopen) {
                    key(view, 49, @" ");
                    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 145 * NSEC_PER_MSEC),
                        dispatch_get_main_queue(), ^{ key(view, 49, @" "); });
                }
                break;
            case 5:
                capture_path = NULL;
                capture_next_frame = YES;
                break;
            default:
                [window performClose:nil];
                return;
        }
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (index == 3 ? 1700 : 420) * NSEC_PER_MSEC),
            dispatch_get_main_queue(), ^{ step(index + 1, mode); });
        return;
    }
    if ((index == 0 || index == 2 || index == 3) && (strncmp(mode, "cow-", 4) == 0 || drink || effect || bottle || brewing || cane || fermented || spider || blaze || flint || lava || diamond || portal || netherTravel || netherWart || extension)) {
        [NSApp activateIgnoringOtherApps:YES];
        [window makeKeyAndOrderFront:nil];
    }
    if (strncmp(mode, "title-center-", 13) == 0) {
        BOOL nativeToggle = strcmp(mode, "title-center-native") == 0;
        if (index == 0 && nativeToggle) {
            fprintf(stderr, "title_qa_before_fullscreen=%d\n",
                (window.styleMask & NSWindowStyleMaskFullScreen) != 0);
            [window toggleFullScreen:nil];
        } else if (index == 1) {
            fprintf(stderr, "title_qa_fullscreen=%d width=%.0f height=%.0f\n",
                (window.styleMask & NSWindowStyleMaskFullScreen) != 0,
                view.bounds.size.width, view.bounds.size.height);
            capture_next_frame = YES;
        } else if (index == 2) {
            const char *scaleValue = getenv("TITLE_QA_GUI_SCALE");
            CGFloat scale = scaleValue ? atof(scaleValue) : 2;
            CGFloat w = view.bounds.size.width, h = view.bounds.size.height;
            BOOL fullscreen = (window.styleMask & NSWindowStyleMaskFullScreen) != 0;
            CGFloat y = fullscreen ? h / 2 - 12 * scale : (floor(ceil(h / scale) / 4) + 58) * scale;
            mouse(view, floor(w / 2), y, YES);
        } else if (index >= 3) {
            [window performClose:nil];
            return;
        }
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (index == 0 ? 1400 : 400) * NSEC_PER_MSEC),
            dispatch_get_main_queue(), ^{ step(index + 1, mode); });
        return;
    }
    if (strcmp(mode, "fullscreen-title") == 0) {
        if (index == 0) {
            fprintf(stderr, "title_qa_fullscreen=%d width=%.0f height=%.0f\n",
                (window.styleMask & NSWindowStyleMaskFullScreen) != 0,
                view.bounds.size.width, view.bounds.size.height);
            capture_next_frame = YES;
        } else if (index == 1) {
            mouse(view, center * 2, (floor(height / 2) - 12) * 2, YES);
        } else {
            [window performClose:nil];
            return;
        }
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC),
            dispatch_get_main_queue(), ^{ step(index + 1, mode); });
        return;
    }
    if (strcmp(mode, "effect-settings") == 0) {
        if (index == 0) mouse(view, (center - 50) * 2, (floor(height / 4) + 154) * 2, YES);
        else if (index == 1) mouse(view, (center + 80) * 2, 78, YES);
        else if (index == 2) mouse(view, (center - 80) * 2, 316, YES);
        else if (index <= 4) key(view, 53, @"\033");
        else { [window performClose:nil]; return; }
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC),
            dispatch_get_main_queue(), ^{ step(index + 1, mode); });
        return;
    }
    if (strcmp(mode, "sneak-toggle-settings") == 0) {
        if (index == 0) mouse(view, (center - 50) * 2, (floor(height / 4) + 154) * 2, YES);
        else if (index == 1) mouse(view, (center + 80) * 2, 246, YES);
        else if (index == 2) mouse(view, (center - 80) * 2, 140, YES);
        else if (index <= 4) key(view, 53, @"\033");
        else { [window performClose:nil]; return; }
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 350 * NSEC_PER_MSEC),
            dispatch_get_main_queue(), ^{ step(index + 1, mode); });
        return;
    }
    CGFloat catalog_x = floor((width - 445) / 2);
    CGFloat x = catalog_x + 225;
    CGFloat y = floor((height - 269) / 2) + 22;
    void (^slot)(int, int, BOOL) = ^(int dx, int dy, BOOL click){ mouse(view, (x + dx) * 2, (y + dy) * 2, click); };
    void (^catalog)(int, int) = ^(int dx, int dy){ mouse(view, (catalog_x + dx) * 2, (y + dy) * 2, YES); };
    if (strncmp(mode, "look-", 5) == 0) {
        if (index == 0 && strcmp(mode, "look-ghost") == 0) {
            catalog(137, 58); // Oak planks, with no oak log in either inventory section.
        } else if (index == 0 && strcmp(mode, "look-search") == 0) {
            catalog(198, -12);
        } else if (index == 1) {
            catalog(24, 31);
        } else if (index >= 2 && index <= 4) {
            unsigned short codes[] = {34, 15, 31};
            NSString *letters[] = {@"i", @"r", @"o"};
            key(view, codes[index - 2], letters[index - 2]);
        } else {
            BOOL right = strcmp(mode, "look-left") != 0;
            if (strcmp(mode, "look-front") == 0) {
                slot(44, 47, NO);
            } else {
                slot(right ? 127 : 4, right ? 13 : 78, NO);
            }
            fprintf(stderr, "backpack_preview_pointer mode=%s\n", mode);
            return;
        }
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 230 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ step(index + 1, mode); });
        return;
    }
    BOOL bench = strcmp(mode, "workbench-extension") == 0;
    BOOL large = strcmp(mode, "double-chest-extension") == 0;
    BOOL chest = large || strcmp(mode, "chest-extension") == 0;
    if (index == 0) mouse(view, center * 2, (floor(height / 4) + 58) * 2, YES);
    else if (index == 1) mouse(view, center * 2, 130, YES);
    else if (index == 2) mouse(view, (center - 80) * 2, (height - 42) * 2, YES);
    else if (netherWart) {
        BOOL harvest = strcmp(mode, "nether-wart-harvest") == 0;
        BOOL replant = strcmp(mode, "nether-wart-replant") == 0;
        if (index == 3 && (harvest || replant)) {
            CGFloat mx = center * 2, my = floor(height / 2) * 2;
            NSEventType down = harvest ? NSEventTypeLeftMouseDown : NSEventTypeRightMouseDown;
            NSEventType up = harvest ? NSEventTypeLeftMouseUp : NSEventTypeRightMouseUp;
            mouse_button(view, mx, my, down);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 115 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ mouse_button(view, mx, my, up); });
        } else if (index == 4 && harvest) {
            key_event(view, 13, @"w", YES);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 920 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ key_event(view, 13, @"w", NO); });
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 1500 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(5, mode); });
            return;
        } else if (index == (harvest ? 5 : replant ? 4 : 3)) {
            capture_next_frame = YES;
        } else {
            [window performClose:nil];
            return;
        }
    }
    else if (netherTravel) {
        BOOL returnTrip = strcmp(mode, "nether-travel-return") == 0;
        BOOL reopen = strcmp(mode, "nether-travel-reopen") == 0;
        BOOL waiting = strcmp(mode, "nether-travel-wait") == 0;
        if (index == 3) {
            const char *logPath = getenv("BACKPACK_QA_LOG");
            NSString *log = logPath ? [NSString stringWithContentsOfFile:@(logPath)
                encoding:NSUTF8StringEncoding error:nil] : @"";
            NSRange paused = [log rangeOfString:@"screen_changed screen=pause" options:NSBackwardsSearch];
            NSRange playing = [log rangeOfString:@"screen_changed screen=game" options:NSBackwardsSearch];
            if (paused.location != NSNotFound && playing.location != NSNotFound && paused.location > playing.location) {
                mouse(view, center * 2, (floor((height - 170) / 4) + 60) * 2, YES);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(index, mode); });
                return;
            }
            if (!reopen) {
                key_event(view, 13, @"w", YES);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (returnTrip ? 230 : 250) * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ key_event(view, 13, @"w", NO); });
            }
            int delay = (returnTrip || waiting) ? 1250 : 5100;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, delay * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(4, mode); });
            return;
        } else if (index == 4 && returnTrip) {
            capture_path = getenv("BACKPACK_QA_REST_FRAME");
            capture_next_frame = capture_path != NULL;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 200 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                key_event(view, 1, @"s", YES);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 230 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ key_event(view, 1, @"s", NO); });
            });
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 5100 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(5, mode); });
            return;
        } else if (index == (returnTrip ? 5 : 4)) {
            capture_path = NULL;
            capture_next_frame = YES;
        } else {
            [window performClose:nil];
            return;
        }
    }
    else if (fermented) {
        BOOL reopen = strcmp(mode, "fermented-eye-reopen") == 0;
        if (reopen) {
            if (index == 3) capture_next_frame = YES;
            else { [window performClose:nil]; return; }
        } else if (index == 3) {
            CGFloat mx = center * 2, my = floor(height / 2) * 2;
            mouse_button(view, mx, my, NSEventTypeLeftMouseDown);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 100 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                mouse_button(view, mx, my, NSEventTypeLeftMouseUp);
            });
        } else if (index == 4) {
            key_event(view, 13, @"w", YES);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                key_event(view, 13, @"w", NO);
                step(5, mode);
            });
            return;
        } else if (index == 5) key(view, 14, @"e");
        else if (index >= 6 && index <= 13) {
            const int places[][2] = {{29,234}, {117,42}, {47,234}, {99,60}, {65,234}, {99,42}, {158,51}, {29,234}};
            slot(places[index - 6][0], places[index - 6][1], YES);
        } else if (index == 14) capture_next_frame = YES;
        else { [window performClose:nil]; return; }
    }
    else if (cane) {
        BOOL harvest = strcmp(mode, "sugar-cane-harvest") == 0;
        BOOL reopen = strcmp(mode, "sugar-cane-reopen") == 0;
        if (index == 3 && !reopen) {
            CGFloat mx = center * 2, my = floor(height / 2) * 2;
            NSEventType down = harvest ? NSEventTypeLeftMouseDown : NSEventTypeRightMouseDown;
            NSEventType up = harvest ? NSEventTypeLeftMouseUp : NSEventTypeRightMouseUp;
            mouse_button(view, mx, my, down);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 100 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ mouse_button(view, mx, my, up); });
            if (harvest) dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 830 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{
                    key_event(view, 13, @"w", YES);
                    key_event(view, 0, @"a", YES);
                    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 360 * NSEC_PER_MSEC),
                        dispatch_get_main_queue(), ^{
                            key_event(view, 13, @"w", NO);
                            key_event(view, 0, @"a", NO);
                        });
                });
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 1400 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(4, mode); });
            return;
        }
        if (harvest && index == 4) key(view, 14, @"e");
        else if (harvest && index == 5) slot(29, 234, YES);
        else if (harvest && index == 6) slot(99, 42, YES);
        else if (harvest && index == 7) slot(158, 51, YES);
        else if (harvest && index == 8) slot(29, 234, YES);
        else if (index == (harvest ? 9 : reopen ? 3 : 4)) capture_next_frame = YES;
        else { [window performClose:nil]; return; }
    }
    else if (effect) {
        BOOL reopen = strcmp(mode, "effect-reopen") == 0;
        BOOL layer_reopen = strcmp(mode, "effect-layer-reopen") == 0;
        BOOL layer_checkpoint = strcmp(mode, "effect-layer-checkpoint") == 0;
        BOOL layer_clear = strcmp(mode, "effect-layer-clear") == 0;
        reopen |= layer_reopen;
        BOOL both = strcmp(mode, "effect-both") == 0;
        both |= layer_checkpoint;
        if (layer_reopen && index == 3) {
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 2750 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(4, mode); });
            return;
        } else if (layer_reopen && index == 4) {
            capture_next_frame = YES;
        } else
        if (reopen && index == 3) {
            capture_next_frame = YES;
        } else if (!reopen && (index == 3 || (both && index == 5))) {
            key(view, 44, @"/");
        } else if (!reopen && index == 4) {
            NSString *command = @"effect give @s speed";
            if (strcmp(mode, "effect-hidden") == 0) command = @"effect give @s speed infinite 1 true";
            if (strcmp(mode, "effect-clear") == 0) command = @"effect clear @s speed";
            if (strcmp(mode, "effect-invalid") == 0) command = @"effect give @s speed 1000001 0";
            if (strcmp(mode, "effect-expire") == 0) command = @"effect give @s speed 1";
            if (layer_checkpoint) command = @"effect give @s speed infinite 0";
            if (layer_clear) command = @"effect clear @s speed";
            command_text(view, command);
        } else if (both && index == 6) {
            command_text(view, layer_checkpoint ? @"effect give @s speed 2 1 true" : @"effect give @s slowness infinite");
        } else if ((!both && !reopen && index == 5) || (both && index == 7)) {
            capture_next_frame = YES;
            if (strcmp(mode, "effect-expire") == 0) {
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 950 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(6, mode); });
                return;
            }
        } else {
            [window performClose:nil];
            return;
        }
    }
    else if (brewing) {
        if (strncmp(mode, "brewing-hoppers-", 16) == 0) {
            BOOL finish = strcmp(mode, "brewing-hoppers-finish") == 0;
            if (index == 3) {
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (finish ? 21200 : 1300) * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(4, mode); });
                return;
            }
            if (index == 4) capture_next_frame = YES;
            else { [window performClose:nil]; return; }
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        }
        BOOL resume = strcmp(mode, "brewing-resume") == 0;
        CGFloat panel_x = floor((width - 176) / 2);
        CGFloat panel_y = floor((height - 220) / 2);
        BOOL mundane = strcmp(mode, "brewing-mundane-drink") == 0;
        if (mundane || strcmp(mode, "brewing-strength-drink") == 0) {
            if (index == 3) mouse(view, center * 2, floor(height / 2) * 2, 2);
            else if (index == 4) {
                mouse(view, (panel_x + (mundane ? 64 : 87)) * 2, (panel_y + (mundane ? 59 : 66)) * 2, NO);
                key(view, 18, @"1");
            } else if (index == 5) key(view, 53, @"\033");
            else if (index == 6) {
                CGFloat mx = center * 2, my = floor(height / 2) * 2;
                shift(view, YES);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 90 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                    mouse_button(view, mx, my, NSEventTypeRightMouseDown);
                    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 1770 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                        mouse_button(view, mx, my, NSEventTypeRightMouseUp);
                        shift(view, NO);
                        step(7, mode);
                    });
                });
                return;
            } else if (index == 7) capture_next_frame = YES;
            else { [window performClose:nil]; return; }
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        }
        if (strcmp(mode, "brewing-blaze-fuel") == 0) {
            if (index == 3) mouse(view, center * 2, floor(height / 2) * 2, 2);
            else if (index == 4) {
                mouse(view, (panel_x + 25) * 2, (panel_y + 25) * 2, NO);
                key(view, 18, @"1");
            } else if (index == 5) capture_next_frame = YES;
            else { [window performClose:nil]; return; }
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        }
        if (strncmp(mode, "brewing-sugar-", 14) == 0) {
            BOOL start = strcmp(mode, "brewing-sugar-start") == 0;
            BOOL finish = strcmp(mode, "brewing-sugar-finish") == 0;
            if (index == 3) {
                mouse(view, center * 2, floor(height / 2) * 2, 2);
                if (finish) {
                    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 20500 * NSEC_PER_MSEC),
                        dispatch_get_main_queue(), ^{ step(4, mode); });
                    return;
                }
            } else if (index == 4 && start) {
                mouse(view, (panel_x + 87) * 2, (panel_y + 25) * 2, NO);
                key(view, 18, @"1");
            } else if (index == 4 && !finish) {
                mouse(view, (panel_x + 64) * 2, (panel_y + 59) * 2, NO);
                key(view, 18, @"1");
            } else if (index == 5 && !start && !finish) {
                key(view, 53, @"\033");
            } else if (index == 6 && !start && !finish) {
                CGFloat mx = center * 2, my = floor(height / 2) * 2;
                shift(view, YES);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 90 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{
                        mouse_button(view, mx, my, NSEventTypeRightMouseDown);
                        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 1900 * NSEC_PER_MSEC),
                            dispatch_get_main_queue(), ^{
                                mouse_button(view, mx, my, NSEventTypeRightMouseUp);
                                shift(view, NO);
                                step(7, mode);
                            });
                    });
                return;
            } else if (index == (start ? 5 : finish ? 4 : 7)) {
                capture_next_frame = YES;
            } else { [window performClose:nil]; return; }
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 450 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        }
        if (index == 3) mouse(view, center * 2, floor(height / 2) * 2, 2);
        else if (!resume && index >= 4 && index <= 8) {
            int positions[][2] = {{64, 59}, {87, 66}, {110, 59}, {87, 25}, {25, 25}};
            unsigned short codes[] = {18, 19, 20, 21, 23};
            int slot = index - 4;
            mouse(view, (panel_x + positions[slot][0]) * 2, (panel_y + positions[slot][1]) * 2, NO);
            key(view, codes[slot], [NSString stringWithFormat:@"%d", slot + 1]);
        } else if (index == (resume ? 4 : 9)) {
            capture_next_frame = YES;
            unsigned wait = resume ? 20500 : 3000;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, wait * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        } else if (index == (resume ? 5 : 10)) {
            capture_next_frame = YES;
        } else { [window performClose:nil]; return; }
    }
    else if (bottle) {
        BOOL craft = strcmp(mode, "water-bottle-craft") == 0;
        BOOL creative = strcmp(mode, "water-bottle-creative") == 0;
        BOOL reopen = strcmp(mode, "water-bottle-reopen") == 0;
        if (craft) {
            CGFloat panel_x = floor((width - 176) / 2);
            CGFloat panel_y = floor((height - 220) / 2);
            if (index == 3) mouse(view, center * 2, floor(height / 2) * 2, 2);
            else if (index == 4 || index == 9) mouse(view, (panel_x + 7) * 2, (panel_y + 204) * 2, YES);
            else if (index == 5) mouse(view, (panel_x + 38) * 2, (panel_y + 25) * 2, 2);
            else if (index == 6) mouse(view, (panel_x + 74) * 2, (panel_y + 25) * 2, 2);
            else if (index == 7) mouse(view, (panel_x + 56) * 2, (panel_y + 43) * 2, 2);
            else if (index == 8) mouse(view, (panel_x + 132) * 2, (panel_y + 43) * 2, YES);
            else if (index == 10) capture_next_frame = YES;
            else { [window performClose:nil]; return; }
        } else if ((index == 3 && !reopen) || (index == 4 && creative)) {
            mouse_button(view, center * 2, floor(height / 2) * 2, NSEventTypeRightMouseDown);
            unsigned duration = strcmp(mode, "water-bottle-drink") == 0 ? 2150 : 100;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, duration * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                mouse_button(view, center * 2, floor(height / 2) * 2, NSEventTypeRightMouseUp);
                if (!creative || index == 4) capture_next_frame = YES;
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 400 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            });
            return;
        } else if (index == 3 && reopen) capture_next_frame = YES;
        else { [window performClose:nil]; return; }
    }
    else if (drink) {
        BOOL reopen = strcmp(mode, "milk-drink-reopen") == 0;
        BOOL abort = strcmp(mode, "milk-drink-abort") == 0;
        BOOL switching = strcmp(mode, "milk-drink-switch") == 0;
        BOOL thirdBack = strcmp(mode, "milk-drink-pose-back") == 0;
        BOOL thirdFront = strcmp(mode, "milk-drink-pose-front") == 0;
        BOOL pose = strcmp(mode, "milk-drink-pose") == 0 || thirdBack || thirdFront;
        if (index == 3 && (thirdBack || thirdFront)) {
            key(view, 96, @"\uf704");
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 200 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{
                    if (thirdFront) key(view, 96, @"\uf704");
                    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 250 * NSEC_PER_MSEC),
                        dispatch_get_main_queue(), ^{ step(8, mode); });
                });
            return;
        }
        if (index == 3) {
            if (pose) {
                capture_path = getenv("BACKPACK_QA_REST_FRAME");
                capture_next_frame = YES;
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 250 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(4, mode); });
                return;
            }
            if (!reopen) mouse_button(view, center * 2, floor(height / 2) * 2, NSEventTypeRightMouseDown);
            unsigned wait = (abort || switching || reopen) ? 850 : 2200;
            fprintf(stderr, "milk_window_start mode=%s\n", mode);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, wait * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(4, mode); });
            return;
        }
        if (index == 8 && pose) {
            capture_path = getenv("BACKPACK_QA_REST_FRAME");
            capture_next_frame = YES;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 250 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(4, mode); });
            return;
        }
        if (pose) {
            if (index == 4) {
                mouse_button(view, center * 2, floor(height / 2) * 2, NSEventTypeRightMouseDown);
                fprintf(stderr, "milk_window_start mode=%s\n", mode);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 760 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(5, mode); });
                return;
            }
            if (index == 5) {
                capture_path = NULL;
                capture_next_frame = YES;
            } else if (index == 6) {
                mouse_button(view, center * 2, floor(height / 2) * 2, NSEventTypeRightMouseUp);
            } else { [window performClose:nil]; return; }
        } else
        if (index == 4) {
            if (switching) key(view, 19, @"2");
            if (!switching && !reopen) mouse_button(view, center * 2, floor(height / 2) * 2, NSEventTypeRightMouseUp);
            capture_next_frame = YES;
        } else if (index == 5 && switching) {
            mouse_button(view, center * 2, floor(height / 2) * 2, NSEventTypeRightMouseUp);
        } else {
            [window performClose:nil];
            return;
        }
    }
    else if (portal) {
        if (index == 3) {
            const char *logPath = getenv("BACKPACK_QA_LOG");
            NSString *log = logPath ? [NSString stringWithContentsOfFile:@(logPath)
                encoding:NSUTF8StringEncoding error:nil] : @"";
            NSRange paused = [log rangeOfString:@"screen_changed screen=pause" options:NSBackwardsSearch];
            NSRange playing = [log rangeOfString:@"screen_changed screen=game" options:NSBackwardsSearch];
            if (paused.location != NSNotFound && playing.location != NSNotFound && paused.location > playing.location) {
                mouse(view, center * 2, (floor((height - 170) / 4) + 60) * 2, YES);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(index, mode); });
                return;
            }
            if (strcmp(mode, "portal-reopen") != 0) {
                BOOL breaking = strcmp(mode, "portal-break") == 0 || strcmp(mode, "portal-corner") == 0;
                mouse(view, center * 2, floor(height / 2) * 2, breaking ? 1 : 2);
            }
        } else if (index == 4) {
            capture_next_frame = YES;
        } else if (index == 5 && getenv("BACKPACK_QA_REST_FRAME")) {
            capture_path = getenv("BACKPACK_QA_REST_FRAME");
            capture_next_frame = YES;
        } else { [window performClose:nil]; return; }
    }
    else if (diamond) {
        BOOL craft = strcmp(mode, "diamond-craft") == 0;
        BOOL reopen = strcmp(mode, "diamond-reopen") == 0;
        if (index == 3) {
            const char *logPath = getenv("BACKPACK_QA_LOG");
            NSString *log = logPath ? [NSString stringWithContentsOfFile:@(logPath)
                encoding:NSUTF8StringEncoding error:nil] : @"";
            NSRange paused = [log rangeOfString:@"screen_changed screen=pause" options:NSBackwardsSearch];
            NSRange playing = [log rangeOfString:@"screen_changed screen=game" options:NSBackwardsSearch];
            if (paused.location != NSNotFound && playing.location != NSNotFound && paused.location > playing.location) {
                mouse(view, center * 2, (floor((height - 170) / 4) + 60) * 2, YES);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(index, mode); });
                return;
            }
        }
        if (craft) {
            CGFloat panel_x = floor((width - 176) / 2);
            CGFloat panel_y = floor((height - 220) / 2);
            if (index == 3) mouse(view, center * 2, floor(height / 2) * 2, 2);
            else if (index >= 4 && index <= 12) {
                const int slots[][3] = {{7,204,1}, {38,25,2}, {56,25,2}, {74,25,2},
                    {25,204,1}, {56,43,2}, {56,61,2}, {132,43,1}, {7,204,1}};
                const int *position = slots[index - 4];
                mouse(view, (panel_x + position[0]) * 2, (panel_y + position[1]) * 2, position[2]);
            } else if (index == 13) capture_next_frame = YES;
            else { [window performClose:nil]; return; }
        } else if (index == 3 && !reopen) {
            unsigned hold = 1800;
            if (strcmp(mode, "diamond-deep") == 0) hold = 2200;
            if (strcmp(mode, "diamond-stone") == 0) hold = 4450;
            if (strcmp(mode, "diamond-obsidian") == 0 || strcmp(mode, "diamond-worn") == 0) hold = 10500;
            CGFloat mx = center * 2, my = floor(height / 2) * 2;
            mouse_button(view, mx, my, NSEventTypeLeftMouseDown);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, hold * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                mouse_button(view, mx, my, NSEventTypeLeftMouseUp);
                capture_next_frame = YES;
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 480 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            });
            return;
        } else if (index == 3 && reopen) {
            capture_next_frame = YES;
        } else { [window performClose:nil]; return; }
    }
    else if (lava) {
        if (index == 3) {
            const char *logPath = getenv("BACKPACK_QA_LOG");
            NSString *log = logPath ? [NSString stringWithContentsOfFile:@(logPath)
                encoding:NSUTF8StringEncoding error:nil] : @"";
            NSRange paused = [log rangeOfString:@"screen_changed screen=pause" options:NSBackwardsSearch];
            NSRange playing = [log rangeOfString:@"screen_changed screen=game" options:NSBackwardsSearch];
            if (paused.location != NSNotFound && playing.location != NSNotFound && paused.location > playing.location) {
                mouse(view, center * 2, (floor((height - 170) / 4) + 60) * 2, YES);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 400 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ step(index, mode); });
                return;
            }
            if (strcmp(mode, "lava-bucket") == 0 || strcmp(mode, "lava-pour") == 0 || strcmp(mode, "lava-source") == 0
                    || strcmp(mode, "lava-flow") == 0) {
                mouse(view, center * 2, floor(height / 2) * 2, 2);
            }
            capture_next_frame = YES;
            int delay = strcmp(mode, "lava-pending") == 0 ? 280 : 600;
            if (strcmp(mode, "lava-reopen") == 0) delay = 2000;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, delay * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        }
        [window performClose:nil];
        return;
    }
    else if (flint) {
        BOOL craft = strcmp(mode, "flint-craft") == 0;
        BOOL mine = craft || strcmp(mode, "flint-gravel") == 0;
        BOOL air = strcmp(mode, "flint-air") == 0;
        if (index == 3 && mine) {
            CGFloat mx = center * 2, my = floor(height / 2) * 2;
            mouse_button(view, mx, my, NSEventTypeLeftMouseDown);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 1200 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                mouse_button(view, mx, my, NSEventTypeLeftMouseUp);
                key_event(view, 13, @"w", YES);
                if (craft) {
                    key_event(view, 2, @"d", YES);
                    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 185 * NSEC_PER_MSEC),
                        dispatch_get_main_queue(), ^{ key_event(view, 2, @"d", NO); });
                }
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (craft ? 670 : 500) * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{
                    key_event(view, 13, @"w", NO);
                    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 400 * NSEC_PER_MSEC),
                        dispatch_get_main_queue(), ^{ step(index + 1, mode); });
                });
            });
            return;
        }
        if (craft && index == 4) key(view, 14, @"e");
        else if (craft && index >= 5 && index <= 10) {
            const int places[][2] = {{29,234}, {99,42}, {47,234}, {117,42}, {158,51}, {29,234}};
            slot(places[index - 5][0], places[index - 5][1], YES);
        } else if (craft && index == 11) capture_next_frame = YES;
        else if (!mine && index == 3) {
            capture_next_frame = YES;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (air ? 220 : 2600) * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        } else if (!craft && mine && index == 4) capture_next_frame = YES;
        else { [window performClose:nil]; return; }
    }
    else if (blaze) {
        if (strcmp(mode, "blaze-craft") == 0) {
            if (index == 3) key(view, 14, @"e");
            else if (index >= 4 && index <= 7) {
                const int slots[][2] = {{29, 234}, {99, 42}, {158, 51}, {29, 234}};
                slot(slots[index - 4][0], slots[index - 4][1], YES);
            } else if (index == 8) capture_next_frame = YES;
            else { [window performClose:nil]; return; }
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        }
        BOOL spawn = strcmp(mode, "blaze-spawn") == 0;
        BOOL hit = strcmp(mode, "blaze-hit") == 0;
        BOOL combat = hit || strcmp(mode, "blaze-kill") == 0;
        BOOL reopen = strcmp(mode, "blaze-reopen") == 0 || strcmp(mode, "blaze-reopen-active") == 0;
        if (index == 3) {
            if (combat) {
                CGFloat mx = center * 2, my = floor(height / 2) * 2;
                mouse_button(view, mx, my, NSEventTypeLeftMouseDown);
                dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 140 * NSEC_PER_MSEC),
                    dispatch_get_main_queue(), ^{ mouse_button(view, mx, my, NSEventTypeLeftMouseUp); });
            }
            int delay = combat ? 680 : (reopen ? 280 : (spawn ? 6650 : 4720));
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, delay * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(4, mode); });
            return;
        } else if (index == 4 && combat && !hit) {
            key_event(view, 13, @"w", YES);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 760 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ key_event(view, 13, @"w", NO); });
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 1350 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(5, mode); });
            return;
        } else if (index == (combat && !hit ? 5 : 4)) {
            capture_next_frame = YES;
        } else {
            [window performClose:nil];
            return;
        }
    }
    else if (spider) {
        BOOL combat = strcmp(mode, "spider-combat") == 0;
        if (index == 3) {
            if (strcmp(mode, "spider-inventory") == 0) key(view, 14, @"e");
            capture_next_frame = YES;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 500 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        }
        if (index == 4 && (combat || strcmp(mode, "spider-wall") == 0)) {
            mouse(view, center * 2, floor(height / 2) * 2, YES);
        } else if (index == 5 && combat) {
            key_event(view, 13, @"w", YES);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 370 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ key_event(view, 13, @"w", NO); });
        } else if (index >= 6) {
            [window performClose:nil];
            return;
        }
    }
    else if (strncmp(mode, "cow-", 4) == 0) {
        const char *logPath = getenv("BACKPACK_QA_LOG");
        NSString *log = logPath ? [NSString stringWithContentsOfFile:@(logPath)
            encoding:NSUTF8StringEncoding error:nil] : @"";
        NSRange paused = [log rangeOfString:@"screen_changed screen=pause" options:NSBackwardsSearch];
        NSRange playing = [log rangeOfString:@"screen_changed screen=game" options:NSBackwardsSearch];
        if ((index == 3 || index == 4) && paused.location != NSNotFound
                && (playing.location == NSNotFound || paused.location > playing.location)) {
            mouse(view, center * 2, (floor((height - 170) / 4) + 60) * 2, YES);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 400 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(3, mode); });
            return;
        }
        if (index == 3) {
            BOOL natural = strcmp(mode, "cow-natural") == 0;
            if (strcmp(mode, "cow-wheat") == 0) key(view, 19, @"2");
            BOOL milk = strncmp(mode, "cow-milk-", 9) == 0;
            BOOL feed = strncmp(mode, "cow-feed-", 9) == 0;
            BOOL birth = strcmp(mode, "cow-feed-birth") == 0;
            BOOL observe = birth || strcmp(mode, "cow-feed-courtship") == 0 || strcmp(mode, "cow-feed-mature") == 0;
            if (milk && strcmp(mode, "cow-milk-reopen") != 0 && [log rangeOfString:@"cow_milk survival="].location == NSNotFound) {
                mouse(view, center * 2, floor(height / 2) * 2, 2);
            }
            if (feed && !observe && [log rangeOfString:@"cow_feed survival="].location == NSNotFound) {
                mouse(view, center * 2, floor(height / 2) * 2, 2);
            }
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, (natural ? 9500 : birth ? 3500 : (milk || feed) ? 850 : 3300) * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{ step(index + 1, mode); });
            return;
        }
        if (index == 4) {
            if (strcmp(mode, "cow-milk-creative") == 0 || strcmp(mode, "cow-feed-repeat") == 0) {
                mouse(view, center * 2, floor(height / 2) * 2, 2);
            }
            capture_next_frame = getenv("BACKPACK_QA_FRAME") != NULL;
        }
        else { [window performClose:nil]; return; }
    }
    else if (strcmp(mode, "sneak-use") == 0) {
        if (index == 3) shift(view, YES);
        else if (index == 4) mouse(view, center * 2, floor(height / 2) * 2, 2);
        else if (index == 5) shift(view, NO);
        else { [window performClose:nil]; return; }
    }
    else if (strcmp(mode, "sneak-toggle-play") == 0 || strcmp(mode, "sneak-hold-play") == 0) {
        fprintf(stderr, "sneak_qa_step=%d\n", index);
        if (index == 3 || index == 9) shift(view, YES);
        else if (index == 4 || index == 10) shift(view, NO);
        else if (index == 5 || index == 6) key(view, 14, @"e");
        else if (index == 7) {
            capture_next_frame = YES;
        } else if (index == 8) {
            mouse(view, center * 2, floor(height / 2) * 2, 2);
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 125 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{
                    capture_path = getenv("BACKPACK_QA_SWING");
                    capture_next_frame = capture_path != NULL;
                });
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 390 * NSEC_PER_MSEC),
                dispatch_get_main_queue(), ^{
                    capture_path = getenv("BACKPACK_QA_SETTLED");
                    capture_next_frame = capture_path != NULL;
                });
        } else if (index == 11) {
            [window performClose:nil];
            return;
        }
    }
    else if (strcmp(mode, "sneak-mouse-play") == 0) {
        fprintf(stderr, "sneak_qa_step=%d\n", index);
        if (index == 3) middle(view, YES);
        else if (index == 4) middle(view, NO);
        else if (index == 5 || index == 7) key(view, 14, @"e");
        else if (index == 6 || index == 8 || index == 9) {
            middle(view, YES);
            middle(view, NO);
        } else {
            [window performClose:nil];
            return;
        }
    }
    else if (strcmp(mode, "blast-furnace") == 0) {
        CGFloat panel_x = floor((width - 176) / 2);
        CGFloat panel_y = floor((height - 220) / 2);
        if (index == 3) mouse(view, center * 2, floor(height / 2) * 2, 2);
        else if (index == 4) capture_next_frame = YES;
        else if (index == 5) mouse(view, (panel_x + 124) * 2, (panel_y + 43) * 2, YES);
        else if (index == 6) mouse(view, (panel_x + 11) * 2, (panel_y + 204) * 2, YES);
        else { [window performClose:nil]; return; }
    }
    else if (bench || chest) {
        CGFloat panel_x = floor((width - 176) / 2);
        CGFloat extra = large ? 54 : 0;
        CGFloat panel_y = floor((height - (bench ? 220 : 222 + extra)) / 2);
        if (index == 3) mouse_button(view, center * 2, floor(height / 2) * 2, NSEventTypeRightMouseDown);
        else if (index == 4) {
            mouse_button(view, center * 2, floor(height / 2) * 2, NSEventTypeRightMouseUp);
            capture_next_frame = YES;
        }
        else if (index == 5) mouse(view, (panel_x + 178) * 2, (panel_y + 181 + extra) * 2, YES);
        else if (index == 6) mouse(view, (panel_x + 169) * 2, (panel_y + 204 + extra) * 2, YES);
        else { [window performClose:nil]; return; }
    }
    else if (strcmp(mode, "hotkeys") == 0) {
        const unsigned short codes[] = {19, 20, 21, 23, 22, 26, 28, 25, 29, 18, 82};
        int action = index - 3;
        if (action == sizeof codes / sizeof codes[0]) capture_next_frame = YES;
        else if (action > sizeof codes / sizeof codes[0]) { [window performClose:nil]; return; }
        else {
            NSString *digit = [@[@"2", @"3", @"4", @"5", @"6", @"7", @"8", @"9", @"0", @"1", @"0"] objectAtIndex:action];
            key(view, codes[action], digit);
        }
    }
    else if (index == 3) key(view, 14, @"e");
    else if (strcmp(mode, "move-and-craft") == 0) {
        const int positions[][2] = {{164,203}, {173,234}, {20,113}, {99,42}, {158,51}, {200,203}};
        int action = index - 4;
        if (action == sizeof positions / sizeof positions[0]) { [window performClose:nil]; return; }
        slot(positions[action][0], positions[action][1], YES);
    } else if (strncmp(mode, "reopen", 6) == 0) {
        if (index == 4) slot(200, 203, NO);
        else if (index == 5) key(view, 29, @"0");
        else { [window performClose:nil]; return; }
    } else if (strcmp(mode, "creative") == 0) {
        if (index == 4) catalog(40, -12);
        else if (index == 5) mouse(view, (catalog_x + 53) * 2, (y + 58) * 2, 2);
        else if (index == 6) slot(182, 113, YES);
        else { [window performClose:nil]; return; }
    } else if (strcmp(mode, "creative-unplaced") == 0) {
        if (index == 4) mouse(view, (catalog_x + 16) * 2, (y + 58) * 2, 2);
        else { [window performClose:nil]; return; }
    } else if (strcmp(mode, "survival-search") == 0) {
        if (index == 4) catalog(198, -12);
        else if (index == 5) catalog(24, 31);
        else if (index == 6) key(view, 14, @"e");
        else if (index == 7) catalog(16, 58);
        else if (index == 8) slot(38, 113, YES);
        else { [window performClose:nil]; return; }
    } else if (strcmp(mode, "auto-fill") == 0) {
        if (index == 4) catalog(117, 58); // Poplar planks.
        else if (index == 5) slot(158, 51, YES);
        else if (index == 6) slot(200, 203, YES);
        else { [window performClose:nil]; return; }
    } else if (strcmp(mode, "ghost-no-pickup") == 0) {
        if (index == 4) catalog(137, 58); // Oak planks, with no oak logs.
        else if (index == 5) slot(158, 51, YES);
        else if (index == 6) slot(38, 113, YES);
        else { [window performClose:nil]; return; }
    }
    fprintf(stderr, "backpack_window_step=%d mode=%s\n", index, mode);
    dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 420 * NSEC_PER_MSEC), dispatch_get_main_queue(), ^{ step(index + 1, mode); });
}

__attribute__((constructor)) static void schedule(void) {
    const char *mode = getenv("BACKPACK_QA_MODE");
    if (mode) dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 2 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
        if (getenv("BACKPACK_QA_FRAME")) {
            Method method = class_getInstanceMethod([NSOpenGLContext class], @selector(flushBuffer));
            if (method) original_flush = method_setImplementation(method, (IMP)flush_buffer);
        }
        [NSEvent addLocalMonitorForEventsMatchingMask:NSEventMaskMouseMoved handler:^NSEvent *(NSEvent *event) { return nil; }];
        step(0, mode);
    });
}
