// A page with one list, and what UIKit tells of it: every touch with its time
// and the offset of the list in every frame.
@import UIKit;
@import WebKit;

static FILE *record;
static NSString *env(NSString *key) { return NSProcessInfo.processInfo.environment[key] ?: @""; }

@interface Window : UIWindow
@end
@implementation Window
- (void)sendEvent:(UIEvent *)event {
    for (UITouch *t in event.allTouches) {
        if (t.phase == UITouchPhaseStationary) continue;
        CGPoint p = [t preciseLocationInView:nil];
        fprintf(record, "touch %.4f %ld %.3f %.3f %.4f\n", t.timestamp * 1000, (long)t.phase, p.x, p.y, CACurrentMediaTime() * 1000);
    }
    [super sendEvent:event];
}
@end

@interface App : UIResponder <UIApplicationDelegate>
@end
@implementation App
- (UISceneConfiguration *)application:(UIApplication *)app configurationForConnectingSceneSession:(UISceneSession *)session options:(UISceneConnectionOptions *)options {
    UISceneConfiguration *c = [UISceneConfiguration configurationWithName:nil sessionRole:session.role];
    c.delegateClass = NSClassFromString(@"Scene");
    return c;
}
@end

@interface Scene : UIResponder <UIWindowSceneDelegate, WKScriptMessageHandler, WKNavigationDelegate>
@property(nonatomic) UIWindow *window;
@property(nonatomic) WKWebView *web;
@property(nonatomic) UIScrollView *list;
@property(nonatomic) CGFloat last;
@property(nonatomic) NSString *bar;
@end
@implementation Scene
- (void)scene:(UIScene *)scene willConnectToSession:(UISceneSession *)session options:(UISceneConnectionOptions *)options {
    record = fopen(env(@"PROBE_OUT").UTF8String, "w");
    setvbuf(record, NULL, _IOLBF, 0);
    self.last = NAN;
    WKWebViewConfiguration *c = [WKWebViewConfiguration new];
    [c.userContentController addScriptMessageHandler:self name:@"said"];
    self.window = [[Window alloc] initWithWindowScene:(UIWindowScene *)scene];
    UIViewController *root = [UIViewController new];
    self.web = [[WKWebView alloc] initWithFrame:self.window.bounds configuration:c];
    self.web.scrollView.contentInsetAdjustmentBehavior = UIScrollViewContentInsetAdjustmentNever;
    self.web.navigationDelegate = self;
    root.view = self.web;
    self.window.rootViewController = root;
    [self.window makeKeyAndVisible];
    NSString *page = [NSString stringWithFormat:@"<!doctype html><meta name=viewport content='width=device-width,initial-scale=1'><style>"
        "html,body{margin:0;height:100%%;overflow:hidden;overscroll-behavior:none;user-select:none}"
        "#list{position:absolute;top:150px;left:0;right:0;height:400px;overflow:auto;overscroll-behavior:contain;background:#eee}"
        "button{display:block;width:100%%;height:50px;touch-action:manipulation}%@</style><div id=list></div><script>"
        "for(let i=0;i<%@;i++){const b=document.createElement('button');b.textContent=i;list.append(b)}"
        "list.scrollTop=%@;const say=t=>webkit.messageHandlers.said.postMessage(t);"
        "if(%@)for(const edge of ['top','bottom']){const b=document.createElement('button');b.textContent=edge;b.style.cssText='position:sticky;background:gold;'+edge+':0';edge==='top'?list.prepend(b):list.append(b)}"
        "for(const n of ['click','pointercancel'])addEventListener(n,e=>say(n+' '+e.target.textContent.slice(0,9)),true)</script>",
        env(@"PROBE_STYLE"), env(@"PROBE_ROWS"), env(@"PROBE_START"), env(@"PROBE_STICKY").length ? @"1" : @"0"];
    [self.web loadHTMLString:page baseURL:nil];
}
- (UIScrollView *)inside:(UIView *)view {
    for (UIView *v in view.subviews) {
        if ([v isKindOfClass:UIScrollView.class] && v != self.web.scrollView) return (UIScrollView *)v;
        UIScrollView *found = [self inside:v];
        if (found) return found;
    }
    return nil;
}
- (void)webView:(WKWebView *)web didFinishNavigation:(WKNavigation *)navigation {
    [[CADisplayLink displayLinkWithTarget:self selector:@selector(tick:)] addToRunLoop:NSRunLoop.mainRunLoop forMode:NSRunLoopCommonModes];
}
- (void)tick:(CADisplayLink *)link {
    if (!self.list) {
        self.list = [self inside:self.web];
        if (!self.list) return;
        UIScrollView *l = self.list;
        fprintf(record, "list %s height %.2f content %.2f rate %.6f bounces %d\n", NSStringFromClass(l.class).UTF8String, l.bounds.size.height, l.contentSize.height, l.decelerationRate, l.bounces);
    }
    for (UIView *v in self.list.subviews) {
        if (![NSStringFromClass(v.class) containsString:@"ScrollIndicator"] || v.bounds.size.height < v.bounds.size.width) continue;
        CALayer *l = v.layer.presentationLayer ?: v.layer;
        CGRect f = l.frame;
        NSString *bar = [NSString stringWithFormat:@"%.2f %.2f %.2f %.2f %.3f", f.origin.x, f.origin.y - self.list.contentOffset.y, f.size.width, f.size.height, v.hidden ? 0 : l.opacity];
        if ([bar isEqualToString:self.bar]) continue;
        self.bar = bar;
        fprintf(record, "bar %.4f %s\n", link.timestamp * 1000, bar.UTF8String);
    }
    CGFloat y = self.list.contentOffset.y;
    if (y == self.last) return;
    self.last = y;
    fprintf(record, "at %.4f %.4f %d\n", link.timestamp * 1000, y, self.list.dragging ? 1 : self.list.decelerating ? 2 : 0);
}
- (void)userContentController:(WKUserContentController *)c didReceiveScriptMessage:(WKScriptMessage *)m {
    fprintf(record, "page %.4f %s\n", CACurrentMediaTime() * 1000, [m.body UTF8String]);
}
@end
int main(int argc, char **argv) {
    @autoreleasepool { return UIApplicationMain(argc, argv, nil, NSStringFromClass(App.class)); }
}
