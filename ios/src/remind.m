// The optional morning reminder, as notifications that the phone shows by itself. Nothing goes over the network.
#import <TargetConditionals.h>

typedef void (*lgtm_answer)(void *context, int says);

#if TARGET_OS_IOS
#import <UIKit/UIKit.h>
#import <UserNotifications/UserNotifications.h>

// What the phone says. `remind.rs` has the same list.
enum { REFUSED, ALLOWED, WAITING, UNASKED };

// Both are only touched while holding UNUserNotificationCenter's lock, since the phone answers on its own threads.
static NSArray *newest;
static BOOL asking;

static void plan(UNUserNotificationCenter *center) {
  for (NSDictionary *one in newest) {
    NSArray<NSNumber *> *on = one[@"on"];
    NSDateComponents *when = [NSDateComponents new];
    when.year = on[0].integerValue; when.month = on[1].integerValue; when.day = on[2].integerValue;
    when.hour = on[3].integerValue; when.minute = on[4].integerValue;
    UNMutableNotificationContent *content = [UNMutableNotificationContent new];
    content.title = one[@"title"]; content.body = one[@"body"]; content.sound = UNNotificationSound.defaultSound;
    UNNotificationTrigger *trigger = [UNCalendarNotificationTrigger triggerWithDateMatchingComponents:when repeats:NO];
    NSString *name = [NSString stringWithFormat:@"morning-%@-%@-%@", on[0], on[1], on[2]];
    [center addNotificationRequest:[UNNotificationRequest requestWithIdentifier:name content:content trigger:trigger] withCompletionHandler:nil];
  }
}

// Replaces every reminder with the ones in `json`: a list of {"on": [year, month, day, hour, minute], "title", "body"}.
// With `ask`, the phone asks for permission if it hasn't yet. A newer list can come while it's asking, and is the one
// that's planned if they allow it. Calls `done` once, on another thread, with one of the answers above.
void lgtm_remind(const char *json, int ask, void *context, lgtm_answer done) {
  @autoreleasepool {
    NSArray *list = [NSJSONSerialization JSONObjectWithData:[@(json) dataUsingEncoding:NSUTF8StringEncoding] options:0 error:nil];
    UNUserNotificationCenter *center = UNUserNotificationCenter.currentNotificationCenter;
    BOOL waiting;
    @synchronized (UNUserNotificationCenter.class) {
      newest = list;
      // Turning the reminder off isn't a reason to offer it again, so an empty list never hears UNASKED.
      waiting = asking || list.count == 0;
      if (ask) asking = YES;
      [center removeAllPendingNotificationRequests];
      [center removeAllDeliveredNotifications];
    }
    void (^answer)(int) = ^(int says) {
      @synchronized (UNUserNotificationCenter.class) {
        if (ask) asking = NO;
        if (says == ALLOWED) plan(center);
      }
      done(context, says);
    };
    if (ask) {
      [center requestAuthorizationWithOptions:UNAuthorizationOptionAlert | UNAuthorizationOptionSound
                            completionHandler:^(BOOL granted, NSError *error) { answer(granted ? ALLOWED : REFUSED); }];
    } else {
      [center getNotificationSettingsWithCompletionHandler:^(UNNotificationSettings *settings) {
        switch (settings.authorizationStatus) {
          case UNAuthorizationStatusNotDetermined: return answer(waiting ? WAITING : UNASKED);
          case UNAuthorizationStatusDenied: return answer(REFUSED);
          default: return answer(ALLOWED);
        }
      }];
    }
  }
}

// Opens this app's page in the phone's Settings.
void lgtm_settings(void) {
  dispatch_async(dispatch_get_main_queue(), ^{
    [UIApplication.sharedApplication openURL:[NSURL URLWithString:UIApplicationOpenSettingsURLString] options:@{} completionHandler:nil];
  });
}

#else
// The tests run on a Mac and never plan a reminder.
void lgtm_remind(const char *json, int ask, void *context, lgtm_answer done) { done(context, 0); }
void lgtm_settings(void) {}
#endif
