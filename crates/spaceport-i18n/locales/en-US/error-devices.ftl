# Why removing or renaming a saved device failed.
# $status is how Herdr's command exited, in the system's words; $detail is
# what it printed.

error-devices-busy = This device is already being removed. Wait for that to finish, then try again.
error-devices-remove = Removing the device failed ({ $status })
error-devices-remove-detail = Removing the device failed ({ $status }): { $detail }
error-devices-rename = Renaming the device failed ({ $status })
error-devices-rename-detail = Renaming the device failed ({ $status }): { $detail }
error-devices-setup-no-profile = This device has no saved profile.
error-devices-setup-label = Device names are at most 128 bytes, without control characters.
# The device command did not answer in time, so it may have finished anyway;
# the device list is read again to show which it is.
error-devices-remove-timeout = Removing the device timed out. It may still finish; the device list shows whether it did.
error-devices-rename-timeout = Renaming the device timed out. It may still finish; the device list shows whether it did.
error-devices-setup-timeout = Saving the device timed out
