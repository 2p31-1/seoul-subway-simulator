// 앱을 고치지 않고 메모리를 나누어 재는 라이브러리. DYLD_INSERT_LIBRARIES로 끼운다.
// 자바스크립트 문맥이 만들어질 때 전역 memory 객체를 넣고, Metal 자원의 생성과 해제를 센다.
// 공개되지 않은 JavaScriptCore 함수를 쓰므로 배포본에 넣지 않는다.
// 자바스크립트가 없는 실행 파일은 MEM_EVERY=<ms>로 잰다. 따로 도는 스레드가 그 간격으로 MEM_LOG에 적고,
// MEM_SIZES=1이면 텍스처를 크기와 형식마다 나누어 센다.
#import <Foundation/Foundation.h>
#import <JavaScriptCore/JavaScriptCore.h>
#import <Metal/Metal.h>
#import <mach/mach.h>
#import <mach/mach_vm.h>
#import <malloc/malloc.h>
#import <objc/runtime.h>
#import <os/lock.h>
#import <pthread.h>

extern JSObjectRef JSGetMemoryUsageStatistics(JSContextRef);
extern void JSSynchronousGarbageCollectForDebugging(JSContextRef);

// --- Metal 자원 ---
static os_unfair_lock lock = OS_UNFAIR_LOCK_INIT;
static NSMutableDictionary<NSString *, NSMutableArray<NSNumber *> *> *live;
static const char key;

static void count(NSString *name, long n, long long bytes) {
  os_unfair_lock_lock(&lock);
  NSMutableArray *a = live[name] ?: (live[name] = [@[ @0, @0 ] mutableCopy]);
  a[0] = @([a[0] longValue] + n);
  a[1] = @([a[1] longLongValue] + bytes);
  os_unfair_lock_unlock(&lock);
}

@interface MemTrack : NSObject {
 @public
  NSString *kind, *name, *shape;
  long long bytes;
}
@end
@implementation MemTrack
- (void)dealloc {
  count(name, -1, -bytes);
}
@end

static IMP swizzle(Class c, SEL s, IMP to) {
  Method m = class_getInstanceMethod(c, s);
  IMP old = method_getImplementation(m);
  // 물려받은 메서드면 이 클래스에만 얹는다.
  if (!class_addMethod(c, s, to, method_getTypeEncoding(m))) method_setImplementation(m, to);
  return old;
}

static void hookLabel(Class c) {
  static NSMutableSet *done;
  os_unfair_lock_lock(&lock);
  if (!done) done = [NSMutableSet new];
  BOOL fresh = ![done containsObject:(id)c];
  if (fresh) [done addObject:(id)c];
  os_unfair_lock_unlock(&lock);
  if (!fresh) return;
  SEL s = @selector(setLabel:);
  IMP old = method_getImplementation(class_getInstanceMethod(c, s));
  swizzle(c, s, imp_implementationWithBlock(^(id self, NSString *label) {
    ((void (*)(id, SEL, NSString *))old)(self, s, label);
    MemTrack *t = objc_getAssociatedObject(self, &key);
    if (t && label.length) {
      count(t->name, -1, -t->bytes);
      t->name = [NSString stringWithFormat:@"%@ %@%@", t->kind, label, t->shape];
      count(t->name, 1, t->bytes);
    }
  }));
}

static id track(id r, NSString *kind, NSString *shape) {
  if (!r) return r;
  MemTrack *t = [MemTrack new];
  t->kind = kind;
  t->shape = shape;
  t->name = [kind stringByAppendingString:shape];
  t->bytes = [(id<MTLResource>)r allocatedSize];
  count(t->name, 1, t->bytes);
  objc_setAssociatedObject(r, &key, t, OBJC_ASSOCIATION_RETAIN);
  hookLabel(object_getClass(r));
  return r;
}

static id<MTLDevice> device;
static void hookDevice(void) {
  device = MTLCreateSystemDefaultDevice();
  Class c = object_getClass(device);
  SEL a = @selector(newBufferWithLength:options:), b = @selector(newTextureWithDescriptor:);
  id (*oldA)(id, SEL, NSUInteger, MTLResourceOptions) =
      (void *)method_getImplementation(class_getInstanceMethod(c, a));
  id (*oldB)(id, SEL, id) = (void *)method_getImplementation(class_getInstanceMethod(c, b));
  // new로 시작하는 메서드는 소유권을 넘긴다. 블록은 그렇지 않으므로 손으로 맞춘다.
  swizzle(c, a, imp_implementationWithBlock(^void *(id self, NSUInteger n, MTLResourceOptions o) {
    void *r = ((void *(*)(id, SEL, NSUInteger, MTLResourceOptions))oldA)(self, a, n, o);
    @autoreleasepool { track((__bridge id)r, @"buffer", @""); }
    return r;
  }));
  swizzle(c, b, imp_implementationWithBlock(^void *(id self, MTLTextureDescriptor *d) {
    void *r = ((void *(*)(id, SEL, id))oldB)(self, b, d);
    @autoreleasepool {
      NSString *shape = getenv("MEM_SIZES") ? [NSString stringWithFormat:@" %lux%lu 밉%lu 형식%lu", d.width, d.height,
                                                        d.mipmapLevelCount, (unsigned long)d.pixelFormat] : @"";
      track((__bridge id)r, @"texture", shape);
    }
    return r;
  }));
}

// --- 프로세스 ---
static NSDictionary *process(void) {
  task_vm_info_data_t v;
  mach_msg_type_number_t n = TASK_VM_INFO_COUNT;
  task_info(mach_task_self(), TASK_VM_INFO, (task_info_t)&v, &n);
  NSMutableDictionary *out = [@{
    @"footprint" : @(v.phys_footprint),
    @"peak" : @(v.ledger_phys_footprint_peak),
    @"rss" : @(v.resident_size),
    @"compressed" : @(v.compressed),
  } mutableCopy];
  // vmmap처럼 영역의 종류마다 더러운 쪽과 압축된 쪽을 더한다.
  NSMutableDictionary *tags = [NSMutableDictionary new];
  mach_vm_address_t at = 0;
  mach_vm_size_t size = 0;
  natural_t depth = 0;
  for (;;) {
    vm_region_submap_info_data_64_t i;
    mach_msg_type_number_t c = VM_REGION_SUBMAP_INFO_COUNT_64;
    if (mach_vm_region_recurse(mach_task_self(), &at, &size, &depth, (vm_region_recurse_info_t)&i, &c)) break;
    if (i.is_submap) { depth++; continue; }
    long long bytes = (long long)(i.pages_dirtied + i.pages_swapped_out) * vm_page_size;
    if (bytes) {
      NSNumber *tag = @(i.user_tag);
      tags[tag] = @([tags[tag] longLongValue] + bytes);
    }
    at += size;
  }
  NSMutableDictionary *named = [NSMutableDictionary new];
  for (NSNumber *t in tags) named[t.stringValue] = tags[t];
  out[@"tags"] = named;
  // 모든 malloc 존에서 쓰는 크기와 잡아 둔 크기.
  malloc_statistics_t s;
  malloc_zone_statistics(NULL, &s);
  out[@"malloc"] = @{@"used" : @(s.size_in_use), @"held" : @(s.size_allocated), @"blocks" : @(s.blocks_in_use)};
  return out;
}

static NSDictionary *metal(void) {
  NSMutableDictionary *gpu = [NSMutableDictionary new];
  os_unfair_lock_lock(&lock);
  for (NSString *k in live) if ([live[k][0] longValue]) gpu[k] = [live[k] copy];
  os_unfair_lock_unlock(&lock);
  return @{@"allocated" : @(device.currentAllocatedSize), @"live" : gpu};
}
static void append(NSDictionary *row) {
  NSMutableData *line = [[NSJSONSerialization dataWithJSONObject:row options:NSJSONWritingSortedKeys error:NULL] mutableCopy];
  [line appendBytes:"\n" length:1];
  const char *path = getenv("MEM_LOG");
  FILE *out = path ? fopen(path, "a") : stderr;
  if (!out) return;
  fwrite(line.bytes, 1, line.length, out);
  path ? fclose(out) : fflush(out);
}
static void *watch(void *every) {
  CFAbsoluteTime start = CFAbsoluteTimeGetCurrent();
  for (;;) {
    @autoreleasepool {
      append(@{@"seconds" : @(CFAbsoluteTimeGetCurrent() - start), @"process" : process(), @"metal" : metal()});
    }
    usleep((useconds_t)(intptr_t)every * 1000);
  }
}

static NSString *text(JSContextRef c, JSValueRef v) {
  JSStringRef s = JSValueToStringCopy(c, v, NULL);
  if (!s) return @"";
  NSString *out = CFBridgingRelease(JSStringCopyCFString(NULL, s));
  JSStringRelease(s);
  return out;
}
static id parse(JSContextRef c, JSValueRef v) {
  JSStringRef s = JSValueCreateJSONString(c, v, 0, NULL);
  if (!s) return NSNull.null;
  NSString *t = CFBridgingRelease(JSStringCopyCFString(NULL, s));
  JSStringRelease(s);
  return [NSJSONSerialization JSONObjectWithData:[t dataUsingEncoding:NSUTF8StringEncoding]
                                         options:NSJSONReadingFragmentsAllowed error:NULL] ?: NSNull.null;
}

/// memory.report(이름, 더 적을 값): 한 줄을 MEM_LOG에 덧붙인다.
static JSValueRef report(JSContextRef c, JSObjectRef f, JSObjectRef t, size_t n, const JSValueRef a[], JSValueRef *e) {
  @autoreleasepool {
    NSDictionary *row = @{
      @"label" : n ? text(c, a[0]) : @"",
      @"extra" : n > 1 ? parse(c, a[1]) : NSNull.null,
      @"js" : parse(c, JSGetMemoryUsageStatistics(c)),
      @"process" : process(),
      @"metal" : metal(),
    };
    append(row);
  }
  return JSValueMakeUndefined(c);
}
/// memory.collect(): 전체 수거를 끝까지 기다린다.
static JSValueRef collect(JSContextRef c, JSObjectRef f, JSObjectRef t, size_t n, const JSValueRef a[], JSValueRef *e) {
  JSSynchronousGarbageCollectForDebugging(c);
  return JSValueMakeUndefined(c);
}
/// memory.hint(): 공개 함수 JSGarbageCollect.
static JSValueRef hint(JSContextRef c, JSObjectRef f, JSObjectRef t, size_t n, const JSValueRef a[], JSValueRef *e) {
  JSGarbageCollect(c);
  return JSValueMakeUndefined(c);
}
/// memory.turn(초): 이 스레드의 실행 고리를 돌린다. 엔진의 수거 타이머가 여기에 걸려 있다.
static JSValueRef turn(JSContextRef c, JSObjectRef f, JSObjectRef t, size_t n, const JSValueRef a[], JSValueRef *e) {
  CFAbsoluteTime end = CFAbsoluteTimeGetCurrent() + (n ? JSValueToNumber(c, a[0], NULL) : 0);
  int r;
  do r = CFRunLoopRunInMode(kCFRunLoopDefaultMode, MAX(0, end - CFAbsoluteTimeGetCurrent()), true);
  while (r == kCFRunLoopRunHandledSource);
  return JSValueMakeNumber(c, r);
}

/// memory.run(명령): 이 프로세스를 들여다보는 도구(malloc_history 등)를 부른다. 번호는 $PID에 있다.
static JSValueRef run(JSContextRef c, JSObjectRef f, JSObjectRef t, size_t n, const JSValueRef a[], JSValueRef *e) {
  setenv("PID", [NSString stringWithFormat:@"%d", getpid()].UTF8String, 1);
  return JSValueMakeNumber(c, n ? system(text(c, a[0]).UTF8String) : -1);
}

static void function(JSContextRef c, JSObjectRef o, const char *name, JSObjectCallAsFunctionCallback f) {
  JSStringRef s = JSStringCreateWithUTF8CString(name);
  JSObjectSetProperty(c, o, s, JSObjectMakeFunctionWithCallback(c, s, f), 0, NULL);
  JSStringRelease(s);
}

static JSGlobalContextRef create(JSClassRef class) {
  JSGlobalContextRef c = JSGlobalContextCreate(class);
  JSObjectRef o = JSObjectMake(c, NULL, NULL);
  function(c, o, "report", report);
  function(c, o, "collect", collect);
  function(c, o, "hint", hint);
  function(c, o, "turn", turn);
  function(c, o, "run", run);
  JSStringRef name = JSStringCreateWithUTF8CString("memory");
  JSObjectSetProperty(c, JSContextGetGlobalObject(c), name, o, 0, NULL);
  JSStringRelease(name);
  NSString *prelude = NSProcessInfo.processInfo.environment[@"MEM_PRELUDE"];
  if (prelude) {
    NSString *source = [NSString stringWithContentsOfFile:prelude encoding:NSUTF8StringEncoding error:NULL];
    JSStringRef s = JSStringCreateWithCFString((__bridge CFStringRef)(source ?: @""));
    JSValueRef e = NULL;
    JSEvaluateScript(c, s, NULL, NULL, 1, &e);
    JSStringRelease(s);
    if (e) NSLog(@"memory: %@", text(c, e));
  }
  return c;
}
/// MEM_BUNDLE이 있으면 앱에 든 웹 묶음 대신 그 파일을 실행한다. 고친 자바스크립트를 앱을 다시 짓지 않고 시험한다.
static JSValueRef evaluate(JSContextRef c, JSStringRef script, JSObjectRef this, JSStringRef url, int line, JSValueRef *e) {
  const char *bundle = getenv("MEM_BUNDLE");
  // 묶음만 이렇게 길다. 나머지는 입력과 조회다.
  if (bundle && JSStringGetLength(script) > 1 << 20) {
    @autoreleasepool {
      NSError *error = nil;
      NSString *source = [NSString stringWithContentsOfFile:@(bundle) encoding:NSUTF8StringEncoding error:&error];
      if (!source) { NSLog(@"memory: %@", error); abort(); }
      JSStringRef s = JSStringCreateWithCFString((__bridge CFStringRef)source);
      JSValueRef out = JSEvaluateScript(c, s, this, url, line, e);
      JSStringRelease(s);
      return out;
    }
  }
  return JSEvaluateScript(c, script, this, url, line, e);
}
__attribute__((used, section("__DATA,__interpose"))) static struct { const void *to, *from; } table[] = {
    {(const void *)create, (const void *)JSGlobalContextCreate},
    {(const void *)evaluate, (const void *)JSEvaluateScript},
};

__attribute__((constructor)) static void start(void) {
  live = [NSMutableDictionary new];
  hookDevice();
  const char *every = getenv("MEM_EVERY");
  pthread_t thread;
  if (every && atoi(every) > 0) pthread_create(&thread, NULL, watch, (void *)(intptr_t)atoi(every));
  unsetenv("DYLD_INSERT_LIBRARIES");
}
