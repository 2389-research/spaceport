# Why a saved session identity record could not be restored.
# Each message reads exactly as its error's Display does, so the window and the
# log say the same thing (docs/i18n.md).

# $scope and $id name the owner two records both hold.
error-identity-duplicate = owner { $scope } { $id } appears in two saved records
# $found is the scheme version the record was saved by, $wanted the one read now.
error-identity-scheme = identity record is scheme { $found }, not scheme { $wanted }
# $slot is the slot the record names, $slots the bookkeeping slots a workspace has.
error-identity-slot = slot { $slot } is not one of the { $slots } bookkeeping slots
# $slot is the slot two saved owners both name.
error-identity-taken = slot { $slot } is held by more than one saved owner
