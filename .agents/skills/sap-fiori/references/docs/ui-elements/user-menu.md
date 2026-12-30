# User Menu

The user menu provides access to user-specific settings and information. It is accessed by clicking on the user profile icon within the shell bar, represented by an avatar.

## Intro

The user menu provides access to user-specific settings and information. It is accessed by clicking on the user profile icon within the shell bar, represented by an avatar.

User menu

## Anatomy

The user menu popover comprises of the following SAP Web Components:

1. **Popover:** Holds all the content of the user menu. The popover represents the user currently signed in and contains the following information:
2. **Avatar:** A prominent visual element with the user's profile picture.

   1. If no profile picture is available, the avatar displays the user's initials. If the user is not signed in, an icon is displayed.
   2. By default, the avatar is non-interactive, but can be configured to be interactive.
   3. The edit badge is rendered only when the avatar is configured as interactive.
3. **Title:** A UI element that displays the user's first and last name.
4. **Subtitle 1:** Shows the unique identifier of the signed-in user, such as an email address or username.
5. **Subtitle 2:** Can display additional details about the user, such as their job role or position.
6. **Additional information:** An extra line intended to present supplementary details. This information is not displayed within the Accounts panel.
7. **Header content area:** An optional generic container that accepts any content component. A typical use case is a message strip for contextual notifications, though the container is intentionally generic to remain future-proof. When empty, it collapses and takes up no space.
8. **"Manage Account" button:** If the product's user profile is managed outside the product itself as a central profile, this button navigates the user to the appropriate experience. Don’t display this button if no central profile is available.
9. **Panel:** If the product supports multiple accounts, this panel lists other accounts the user can sign into.
10. **User menu items:** Displays list items that provide access to standard options, such as *Settings*, *Legal Information*, or *About*. If necessary, you can also include product-specific options that are related to the user.
11. **Submenu:** If necessary, you can add a second-level menu.
12. **"Sign Out":** Procedure to exit the product in a secure manner.
13. **"Manage Accounts" icon button:** Links to the experience where accounts can be managed.

*Image: Anatomy of user menu*

## Behavior and Interaction

### Scrolling

When scrolling, the title snaps into place at the top.

### Avatar interaction modes

- **Non-interactive mode (default):** The avatar is purely informational. It has no edit badge, no click affordance, and isn't in the keyboard tab order. Screen readers announce it as an image.
- **Interactive (optional):** The avatar is actionable (for example, to edit a profile picture). An edit badge is shown on the bottom right. Screen readers announce it as a button.

*Image: The interactive modes of the Avatar*

### Account switch

Selecting another account under *Other Accounts* signs the user into the selected account and switches the view from the original account to the new one.

Switching to another account

### Submenu item selection

If a submenu item is selected, it can be displayed as a subtext for the menu item.

*Image: Show the user menu with two submenu items open. The first subitems in the submenu is selected. This subitem appears as a text below the main menu item.*

Submenu item displayed below the menu item

## Responsiveness

The user menu opens in full screen on Size S for touch-enabled devices.

User menu responsiveness – Size S (touch)

## Related Links

#### Guidelines

- [Shell Bar](shell-bar.md)
