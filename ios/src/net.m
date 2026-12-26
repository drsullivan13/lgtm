// Downloads one small file. Nothing about the player is sent, and nothing is kept: no cookies, no cache.
#import <Foundation/Foundation.h>

typedef void (*lgtm_done)(void *context, long status, const void *bytes, unsigned long length);

// Calls `done` once, on another thread. The status is 0 if there was no answer.
void lgtm_get(const char *url, void *context, lgtm_done done) {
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
    NSURL *from = [NSURL URLWithString:@(url)];
    if (!from) { done(context, 0, NULL, 0); return; }
    [[session dataTaskWithURL:from completionHandler:^(NSData *data, NSURLResponse *response, NSError *error) {
      BOOL ok = !error && [response isKindOfClass:NSHTTPURLResponse.class];
      done(context, ok ? ((NSHTTPURLResponse *)response).statusCode : 0, data.bytes, data.length);
    }] resume];
  }
}
