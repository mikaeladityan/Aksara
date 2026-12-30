//! The permission registry of the Internal Admin keys.

use crate::permission::Permission;

/// The registry grouped by the prefix before `:` (N3), in registry order.
pub(in crate::modules::admin::accounts) fn permission_registry() -> Vec<(String, Vec<Permission>)> {
    let mut groups: Vec<(String, Vec<Permission>)> = Vec::new();
    for permission in Permission::ADMIN {
        let module = permission.key().split(':').next().unwrap_or_default();
        match groups.last_mut() {
            Some((name, keys)) if name == module => keys.push(*permission),
            _ => groups.push((module.to_owned(), vec![*permission])),
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::permission_registry;
    use crate::permission::Permission;

    #[test]
    fn the_registry_groups_every_key_by_prefix() {
        let groups = permission_registry();

        let modules: Vec<&str> = groups.iter().map(|(m, _)| m.as_str()).collect();
        assert_eq!(modules, ["admin_accounts", "admin_org"]);
        assert_eq!(
            groups.iter().map(|(_, k)| k.len()).sum::<usize>(),
            Permission::ADMIN.len()
        );
    }
}
