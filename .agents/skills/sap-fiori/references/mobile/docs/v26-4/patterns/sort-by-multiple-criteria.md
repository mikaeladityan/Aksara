# Sort By Multiple Criteria

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/sort-by-multiple-criteria) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/sort-by-multiple-criteria/usage)

Component: Fiori: MultiSort

## Intro

The sort by multiple criteria pattern is an enhancement to the sorting features in the sort and filter. It allows users to select more than one sorting criterion and set the order in which these criteria will be applied. This advanced sorting feature allows users to prioritize the list of objects to their specific needs so they can find the most important options easily.

*Sort by multiple criteria on mobile (left) and tablet (right) (image omitted)* <!-- offline: ../../media/sort-by-multiple-criteria-01-784bfd32.png -->

*Sort by multiple criteria in compact (left) and expanded window size class (right)*

## Anatomy

Sort by multiple criteria is formed by a group of checkbox cells with the reorder feature.

**A. Sorting Criteria**

The Sort by label indicates the purpose of this selection. The available sorting criteria are presented as a list of checkbox cells. The use of checkboxes hints to users that they can select more than one option.

**B. Drag Handle**

Each option has a drag handle. Users can tap on the drag handle to reorder their selection.

**C. Sort Order (Optional)**

An optional feature that allows user to set the sorting direction for each sorting criteria they selected. Users tap on the text button to toggle between ascending or descending. When possible, describe the sort order in context, for example use “High to Low” and “Low to High” for price instead of “Ascending” and “Descending”.

**D. Helper Text (Optional)**

An optional helper text can be used to provide guidance on how this control works. A brief hint would be helpful to users who may be unfamiliar with this control. If the control is in an error state, an error message will appear in the place of the helper text.

*Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/sort-by-multiple-criteria-02-c34ec106.png -->

*Anatomy of Sort by multiple criteria*

## Behavior and Interaction

### Select

By default, the sorting criteria are display alphabetically, with the default sorting criteria selected at the top. Users can tap on an unselected checkbox cell to select. The newly selected item moves up to be last selected item, above all unselected criteria. As a result, the sorting criteria are ranked based on the order of selection.

*Animation · Select interaction (image omitted)* <!-- offline: ../../media/sort-by-multiple-criteria-03-6acc7212.gif -->

*Select interaction*

### Deselect

Users can tap on a selected checkbox cell to deselect. The deselected cell moves down to rejoin the unselected cells in they default alphabetical order.

*Animation · Deselect interaction (image omitted)* <!-- offline: ../../media/sort-by-multiple-criteria-04-3aaff81b.gif -->

*Deselect interaction*

If all options are deselected, an error message will show up to remind users that at least one sorting criterion needs to be selected in order to show the list of objects.

*Animation · Error interaction (image omitted)* <!-- offline: ../../media/sort-by-multiple-criteria-05-38203dea.gif -->

*Error interaction*

### Reorder

The initial order of the selected criteria is based on the sequence of user selection. Users can drag and drop each selected option by tapping on the drag handle to reorder the list.

*Animation · Reorder interaction (image omitted)* <!-- offline: ../../media/sort-by-multiple-criteria-06-1a57b144.gif -->

*Reorder interaction*

### Toggle Sort Order

Users tap on the text button to toggle between ascending and descending sort orders.

*Animation · Tap to toggle sort order (image omitted)* <!-- offline: ../../media/sort-by-multiple-criteria-07-88794dcc.gif -->

*Tap to toggle sort order*

## Resources

Development: [Multi Sort Form Cell,](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/formcells/multisort-formcell.html) [Multi Sort](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/compose/multisort.html#multi-sort)
