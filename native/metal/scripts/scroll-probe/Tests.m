// Moves one finger as each line of PROBE_LIST says:
//   <name> <rows> <start> <x> <y> <ms>[,<x> <y> <ms>...][/<another finger after it>]
// The first time of a finger is when it goes down, the last one when it leaves.
@import XCTest;

// What XCTest itself uses. Its public gestures wait for the list to rest.
@interface XCPointerEventPath : NSObject
- (instancetype)initForTouchAtPoint:(CGPoint)point offset:(double)offset;
- (void)moveToPoint:(CGPoint)point atOffset:(double)offset;
- (void)liftUpAtOffset:(double)offset;
@end
@interface XCSynthesizedEventRecord : NSObject
- (instancetype)initWithName:(NSString *)name interfaceOrientation:(NSInteger)orientation;
- (void)addPointerEventPath:(XCPointerEventPath *)path;
@end
@protocol Synthesizer
- (void)synthesizeEvent:(XCSynthesizedEventRecord *)record completion:(void (^)(BOOL, NSError *))completion;
@end
@interface XCUIDevice ()
- (id<Synthesizer>)eventSynthesizer;
@end

@interface ScrollProbeTests : XCTestCase
@end
@implementation ScrollProbeTests
- (void)testScroll {
    NSDictionary *env = NSProcessInfo.processInfo.environment;
    NSString *list = [NSString stringWithContentsOfFile:env[@"PROBE_LIST"] encoding:NSUTF8StringEncoding error:nil];
    XCTAssertNotNil(list);
    self.continueAfterFailure = YES;
    XCUIApplication *app = [XCUIApplication new];
    for (NSString *line in [list componentsSeparatedByString:@"\n"]) {
        NSArray *w = [line componentsSeparatedByString:@" "];
        if (w.count < 6) continue;
        NSString *out = [NSString stringWithFormat:@"%@/%@.txt", env[@"PROBE_FOLDER"], w[0]];
        app.launchEnvironment = @{@"PROBE_OUT": out, @"PROBE_ROWS": w[1], @"PROBE_START": w[2], @"PROBE_STYLE": env[@"PROBE_STYLE"] ?: @"", @"PROBE_STICKY": env[@"PROBE_STICKY"] ?: @""};
        [NSFileManager.defaultManager removeItemAtPath:out error:nil];
        [app launch];
        // Touches wait for a page which is not there yet.
        for (int i = 0; i < 300; i++) {
            if ([[NSString stringWithContentsOfFile:out encoding:NSUTF8StringEncoding error:nil] containsString:@"\nat "]) break;
            [NSThread sleepForTimeInterval:.1];
        }
        [NSThread sleepForTimeInterval:.7];
        NSString *fingers = [[w subarrayWithRange:NSMakeRange(3, w.count - 3)] componentsJoinedByString:@" "];
        NSDate *began = [NSDate date];
        for (NSString *finger in [fingers componentsSeparatedByString:@"/"]) {
            // One record would put the fingers close together.
            XCSynthesizedEventRecord *record = [[NSClassFromString(@"XCSynthesizedEventRecord") alloc] initWithName:w[0] interfaceOrientation:1];
            XCPointerEventPath *path;
            double first = 0, end = 0;
            for (NSString *stop in [finger componentsSeparatedByString:@","]) {
                NSArray *v = [stop componentsSeparatedByString:@" "];
                CGPoint p = CGPointMake([v[0] doubleValue], [v[1] doubleValue]);
                double at = [v[2] doubleValue] / 1000;
                if (!path) first = at;
                end = at - first;
                if (path) [path moveToPoint:p atOffset:end];
                else path = [[NSClassFromString(@"XCPointerEventPath") alloc] initForTouchAtPoint:p offset:0];
            }
            [path liftUpAtOffset:end];
            [record addPointerEventPath:path];
            double wait = first + began.timeIntervalSinceNow;
            if (wait > 0) [NSThread sleepForTimeInterval:wait];
            XCTestExpectation *done = [self expectationWithDescription:@"done"];
            [[XCUIDevice.sharedDevice eventSynthesizer] synthesizeEvent:record completion:^(BOOL ok, NSError *error) {
                XCTAssertTrue(ok, @"%@", error);
                [done fulfill];
            }];
            [self waitForExpectations:@[done] timeout:30];
        }
        [NSThread sleepForTimeInterval:4];
        [app terminate];
    }
}
@end
