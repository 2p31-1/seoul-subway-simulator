// Cocoa owns the main thread. The Rust server has already bound its ephemeral port.
#import <AppKit/AppKit.h>
#import <WebKit/WebKit.h>

@interface SeoulWindow : NSObject <NSApplicationDelegate, WKNavigationDelegate, WKScriptMessageHandler>
@property(strong) NSWindow *window;
@property(strong) WKWebView *view;
@property(strong) NSURL *home;
@property(copy) NSString *probe;
@property(copy) NSString *image;
@property BOOL sampling;
@end

@implementation SeoulWindow

- (BOOL)applicationShouldTerminateAfterLastWindowClosed:(NSApplication *)app {
    if (self.probe.length) exit(1);
    return YES;
}

- (void)menu {
    NSMenu *bar = [[NSMenu alloc] init];
    NSMenu *app = [[NSMenu alloc] initWithTitle:@"서울 지하철"];
    [bar addItemWithTitle:@"" action:nil keyEquivalent:@""].submenu = app;
    [app addItemWithTitle:@"서울 지하철 종료" action:@selector(terminate:) keyEquivalent:@"q"];
    NSMenu *edit = [[NSMenu alloc] initWithTitle:@"편집"];
    [bar addItemWithTitle:@"" action:nil keyEquivalent:@""].submenu = edit;
    [edit addItemWithTitle:@"오려두기" action:@selector(cut:) keyEquivalent:@"x"];
    [edit addItemWithTitle:@"복사하기" action:@selector(copy:) keyEquivalent:@"c"];
    [edit addItemWithTitle:@"붙여넣기" action:@selector(paste:) keyEquivalent:@"v"];
    [edit addItemWithTitle:@"전체 선택" action:@selector(selectAll:) keyEquivalent:@"a"];
    NSMenu *window = [[NSMenu alloc] initWithTitle:@"윈도우"];
    [bar addItemWithTitle:@"" action:nil keyEquivalent:@""].submenu = window;
    [window addItemWithTitle:@"홈으로" action:@selector(restart:) keyEquivalent:@"r"].target = self;
    [window addItemWithTitle:@"이전 화면" action:@selector(back:) keyEquivalent:@"["].target = self;
    [window addItem:[NSMenuItem separatorItem]];
    [window addItemWithTitle:@"최소화" action:@selector(performMiniaturize:) keyEquivalent:@"m"];
    [window addItemWithTitle:@"전체 화면" action:@selector(toggleFullScreen:) keyEquivalent:@"f"]
        .keyEquivalentModifierMask = NSEventModifierFlagCommand | NSEventModifierFlagControl;
    [window addItemWithTitle:@"닫기" action:@selector(performClose:) keyEquivalent:@"w"];
    NSApp.mainMenu = bar;
}

- (void)restart:(id)sender {
    [self.view loadRequest:[NSURLRequest requestWithURL:self.home]];
}

- (void)back:(id)sender {
    if (self.view.canGoBack) [self.view goBack];
}

- (void)applicationDidFinishLaunching:(NSNotification *)note {
    [self menu];
    WKWebViewConfiguration *config = [[WKWebViewConfiguration alloc] init];
    config.websiteDataStore = WKWebsiteDataStore.nonPersistentDataStore;
    config.preferences.elementFullscreenEnabled = YES;
    config.mediaTypesRequiringUserActionForPlayback = WKAudiovisualMediaTypeNone;
    WKUserContentController *controller = config.userContentController;
    NSString *script;
    if (self.probe.length) {
        [controller addScriptMessageHandler:self name:@"probe"];
        script = self.probe;
        dispatch_after(dispatch_time(DISPATCH_TIME_NOW, 210 * NSEC_PER_SEC), dispatch_get_main_queue(), ^{
            fprintf(stderr, "FAIL WebKit test timeout\n");
            exit(1);
        });
    } else {
        // Random ports create a fresh origin each launch. Persist only the
        // simulator preference record, never general WebKit storage.
        [controller addScriptMessageHandler:self name:@"settings"];
        NSString *old = [NSUserDefaults.standardUserDefaults stringForKey:@"SimulatorSettings"] ?: @"";
        NSData *json = [NSJSONSerialization dataWithJSONObject:@[old] options:0 error:nil];
        NSString *value = [[NSString alloc] initWithData:json encoding:NSUTF8StringEncoding];
        script = [NSString stringWithFormat:
            @"(()=>{const key='ts:prefs:v1'; let last=%@[0];"
            "if(last&&!localStorage.getItem(key))localStorage.setItem(key,last);"
            "function save(){const next=localStorage.getItem(key);"
            "if(next&&next!==last){webkit.messageHandlers.settings.postMessage(next);last=next}}"
            "setInterval(save,500);addEventListener('pagehide',save)})()",value];
    }
    [controller addUserScript:[[WKUserScript alloc] initWithSource:script
        injectionTime:WKUserScriptInjectionTimeAtDocumentStart forMainFrameOnly:YES]];
    NSRect visible = NSScreen.mainScreen.visibleFrame;
    NSRect frame = NSMakeRect(0,0,MIN(1320,visible.size.width-48),MIN(800,visible.size.height-60));
    self.view = [[WKWebView alloc] initWithFrame:frame configuration:config];
    self.view.navigationDelegate = self;
    self.window = [[NSWindow alloc] initWithContentRect:frame
        styleMask:NSWindowStyleMaskTitled|NSWindowStyleMaskClosable|NSWindowStyleMaskMiniaturizable|NSWindowStyleMaskResizable
        backing:NSBackingStoreBuffered defer:NO];
    self.window.releasedWhenClosed = NO;
    self.window.title = @"서울 지하철 시뮬레이터";
    self.window.contentMinSize = NSMakeSize(640, 440);
    self.window.collectionBehavior = NSWindowCollectionBehaviorFullScreenPrimary;
    self.window.contentView = self.view;
    [self.window center];
    [self.window makeKeyAndOrderFront:nil];
    [self.window makeFirstResponder:self.view];
    [NSRunningApplication.currentApplication activateWithOptions:0];
    [self restart:nil];
}

- (BOOL)localURL:(NSURL *)url {
    return [url.scheme isEqual:self.home.scheme] && [url.host isEqual:self.home.host] &&
           [url.port isEqual:self.home.port];
}

- (void)webView:(WKWebView *)webView decidePolicyForNavigationAction:(WKNavigationAction *)action
    decisionHandler:(void (^)(WKNavigationActionPolicy))decisionHandler {
    BOOL allowed = [self localURL:action.request.URL];
    if (allowed && !action.targetFrame) {
        // The in-game credits link requests a separate tab.
        [webView loadRequest:action.request];
        allowed = NO;
    }
    decisionHandler(allowed ? WKNavigationActionPolicyAllow : WKNavigationActionPolicyCancel);
}

- (void)failure:(NSString *)message {
    fprintf(stderr, "FAIL %s\n", message.UTF8String);
    if (self.probe.length) exit(1);
    NSAlert *alert = [[NSAlert alloc] init];
    alert.messageText = @"시뮬레이터를 불러올 수 없습니다.";
    alert.informativeText = message;
    [alert addButtonWithTitle:@"다시 열기"];
    [alert addButtonWithTitle:@"종료"];
    if ([alert runModal] == NSAlertFirstButtonReturn) [self restart:nil];
    else [NSApp terminate:nil];
}

- (void)webView:(WKWebView *)webView didFailProvisionalNavigation:(WKNavigation *)nav withError:(NSError *)error {
    if (error.code != NSURLErrorCancelled) [self failure:error.localizedDescription];
}
- (void)webView:(WKWebView *)webView didFailNavigation:(WKNavigation *)nav withError:(NSError *)error {
    if (error.code != NSURLErrorCancelled) [self failure:error.localizedDescription];
}
- (void)webViewWebContentProcessDidTerminate:(WKWebView *)webView {
    [self failure:@"WebKit 프로세스가 종료되었습니다."];
}

- (void)snapshot:(NSString *)path completion:(dispatch_block_t)done {
    [self.view takeSnapshotWithConfiguration:nil completionHandler:^(NSImage *image, NSError *error){
        if (!image || error) [self failure:error.localizedDescription ?: @"Snapshot failed"];
        NSBitmapImageRep *bitmap = [NSBitmapImageRep imageRepWithData:image.TIFFRepresentation];
        // Probe the centre, away from the floating HUD in the corners. A
        // blank WebGL layer can otherwise leave a perfectly readable HUD.
        CGFloat low = 1, high = 0;
        for (int y=5; y<15; y++) for (int x=5; x<15; x++) {
            NSColor *sample = [bitmap colorAtX:bitmap.pixelsWide*x/20 y:bitmap.pixelsHigh*y/20];
            NSColor *rgb = [sample colorUsingColorSpace:NSColorSpace.sRGBColorSpace];
            CGFloat luma = .21*rgb.redComponent + .72*rgb.greenComponent + .07*rgb.blueComponent;
            low = MIN(low, luma);
            high = MAX(high, luma);
        }
        NSData *png = [bitmap representationUsingType:NSBitmapImageFileTypePNG properties:@{}];
        if (![png writeToFile:path atomically:YES]) [self failure:@"Cannot write snapshot"];
        if (high-low < .08) [self failure:@"Blank centre in the WebKit snapshot"];
        fprintf(stderr,"SNAPSHOT %s\n",path.UTF8String);
        done();
    }];
}

- (void)userContentController:(WKUserContentController *)controller didReceiveScriptMessage:(WKScriptMessage *)message {
    if (!message.frameInfo.mainFrame || ![self localURL:message.frameInfo.request.URL]) return;
    if ([message.name isEqual:@"settings"]) {
        if ([message.body isKindOfClass:NSString.class] && [message.body length]<16384) {
            [NSUserDefaults.standardUserDefaults setObject:message.body forKey:@"SimulatorSettings"];
        }
        return;
    }
    if (!self.probe.length || ![message.body isKindOfClass:NSDictionary.class]) return;
    NSString *type = message.body[@"type"], *text = message.body[@"text"];
    if ([type isEqual:@"fail"]) [self failure:text];
    fprintf(stderr,"%s\n",text.UTF8String);
    if ([type isEqual:@"menu"]) {
        NSString *menu = [self.image.stringByDeletingLastPathComponent stringByAppendingPathComponent:@"menu.png"];
        [self snapshot:menu completion:^{
            [self.view evaluateJavaScript:@"document.querySelector('#drive').click()" completionHandler:^(id result,NSError *error){
                if (error) [self failure:error.localizedDescription];
            }];
        }];
        return;
    }
    if (![type isEqual:@"pass"] || self.sampling) return;
    self.sampling = YES;
    [self snapshot:self.image completion:^{
        fprintf(stderr,"PASS\n");
        exit(0);
    }];
}
@end

int seoul_window(const char *url, const char *probe, const char *image) {
    @autoreleasepool {
        [NSApplication sharedApplication];
        [NSApp setActivationPolicy:NSApplicationActivationPolicyRegular];
        SeoulWindow *host = [[SeoulWindow alloc] init];
        host.home = [NSURL URLWithString:[NSString stringWithUTF8String:url]];
        host.probe = [NSString stringWithUTF8String:probe];
        host.image = [NSString stringWithUTF8String:image];
        NSApp.delegate = host;
        [NSApp run];
        return host.probe.length ? 1 : 0;
    }
}
