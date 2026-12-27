// Asks a server for something small. Nothing is kept: no cookies, no cache.
#import <Foundation/Foundation.h>

typedef void (*lgtm_done)(void *context, long status, const void *bytes, unsigned long length);

// Calls `done` once, on another thread. The status is 0 if there was no answer.
// `headers` has `count` names, each followed by its value.
void lgtm_call(const char *method, const char *url, const char *const *headers, int count, const char *body, void *context, lgtm_done done) {
  @autoreleasepool {
    static NSURLSession *session;
    static dispatch_once_t once;
    dispatch_once(&once, ^{
      NSURLSessionConfiguration *c = NSURLSessionConfiguration.ephemeralSessionConfiguration;
      c.URLCache = nil;
      c.HTTPShouldSetCookies = NO;
      c.HTTPCookieAcceptPolicy = NSHTTPCookieAcceptPolicyNever;
      c.requestCachePolicy = NSURLRequestReloadIgnoringLocalCacheData;
      c.timeoutIntervalForRequest = 15;
      c.timeoutIntervalForResource = 30;
      session = [NSURLSession sessionWithConfiguration:c];
    });
    NSURL *to = [NSURL URLWithString:@(url)];
    if (!to) { done(context, 0, NULL, 0); return; }
    NSMutableURLRequest *request = [NSMutableURLRequest requestWithURL:to];
    request.HTTPMethod = @(method);
    for (int i = 0; i < count; i++) [request setValue:@(headers[2 * i + 1]) forHTTPHeaderField:@(headers[2 * i])];
    if (body) request.HTTPBody = [@(body) dataUsingEncoding:NSUTF8StringEncoding];
    [[session dataTaskWithRequest:request completionHandler:^(NSData *data, NSURLResponse *response, NSError *error) {
      BOOL ok = !error && [response isKindOfClass:NSHTTPURLResponse.class];
      done(context, ok ? ((NSHTTPURLResponse *)response).statusCode : 0, data.bytes, data.length);
    }] resume];
  }
}
