#!/usr/bin/env bash
# Close Chrome tabs matching a URL substring in one shot.
# Usage: ./chrome_close_tab.sh "chatgpt.com"
PATTERN="${1:?Provide URL substring to match}"
osascript -e "tell application \"Google Chrome\"
  repeat with w in windows
    set i to 1
    repeat with t in tabs of w
      if URL of t contains \"$PATTERN\" then
        close tab i of w
      else
        set i to i + 1
      end if
    end repeat
  end repeat
end tell"
