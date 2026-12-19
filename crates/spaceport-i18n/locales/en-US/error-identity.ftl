# Why a saved session identity record could not be restored.

# $scope and $id name the owner two records both hold.
error-identity-duplicate = Session identity owner { $scope } { $id } appears in two saved records
# $found is the scheme version the record was saved by, $wanted the one read now.
error-identity-scheme = Session identity record is scheme { $found }, not scheme { $wanted }
# $slot is the slot the record names, $slots the bookkeeping slots a workspace has.
error-identity-slot = Session identity slot { $slot } is not one of the { $slots } slots
# $slot is the slot two saved owners both name.
error-identity-taken = Session identity slot { $slot } is held by more than one saved owner
