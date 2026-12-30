# Timeline View

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/timeline/timeline-view) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/timeline/timeline-view/usage)

Component: Fiori: TimelineView

## Intro

The timeline view displays a list of items such as tasks, events, or meetings in chronological order. The information in the timeline view is presented as tappable cells that show the most important information about the object. The timeline view may be filtered or searched.

*Timeline on mobile (left) and tablet (right) (image omitted)* <!-- offline: ../../../media/timeline-view-01-eb69592a.png -->

*Timeline on mobile (left) and tablet (right)*

## Usage

**Do**

- Use the timeline cells to show a brief and concise overview of the object.
- Use the timeline view to organize objects based on due date or time.
- Use the timeline view to indicate the status of different objects.

**Don't**

Don’t show all the object’s details in the timeline cell. To view details, the user can tap to drill down into the cell’s details.

## Anatomy

### Timeline View

The timeline view contains a chronological axis with timestamps on the left and timeline cells to the right of the axis.

The timeline can be filtered and searched using the local search behavior.

**A. Header**

The header shows the parent time unit (month, day, etc.) of the timeline cells with a customizable format.

**B. Now Indicator**

The now indicator indicates today’s timeline cell(s). It appears on top of the first cell with current tense or the cell with future tense that is closest to now.

**C. Timeline Start / End Cells (Optional)**

Differentiated by a diamond shaped node, a start or end node indicates the beginning or end of the timeline.

**D. Timeline Cells**

The timeline cells provide concise key information about timeline objects. These may be tappable to drill down into full details.

*Timeline view anatomy (image omitted)* <!-- offline: ../../../media/timeline-view-02-f4405a25.png -->

*Timeline view anatomy*

### Timeline Cell

The timeline cell contains the title of the object along with other key information. Designed for flexibility, information may be hidden or formatted according to the user’s needs. These cells may also be made tappable to allow the user to navigate to the object details.

**A. Timestamp Column**

The timestamp column displays the timeline cell timestamp. The timestamp may have a flexible format. Underneath the timestamp, a non-interactive icon may be displayed to indicate more information upon drill down.

**B. Node and Node Line**

The nodes and node lines indicate the status and tense of the timeline view object by using color, shape, and icons. See variations below for details.

**C. Timeline Title**

The timeline title provides a concise overview of the timeline object. The timeline title may wrap to two lines before truncating.

**D. Status Stack**

The status stack provides 2 statuses of the timeline object.

**E. Description**

The description may wrap to three lines before truncating.

**F. Attributes**

The two attributes provide additional information about the timeline object. Attributes cannot exceed one line.

*Timeline cell anatomy (image omitted)* <!-- offline: ../../../media/timeline-view-03-f6500700.png -->

*Timeline cell anatomy*

## Behavior and Interaction

The navigation to a timeline view depends on the application’s information architecture and navigation paradigm.

Users can scroll through the timeline to view any number of objects in the past, present, or future. The header is fixed to help users keep track of their place on the timeline. Users may tap on a timeline cell to drill down into the object’s details on another page.

*User taps on a timeline cell to navigate to full details (image omitted)* <!-- offline: ../../../media/timeline-view-04-144ab949.png -->

*User taps on a timeline cell to navigate to full details*

## Variations

Through shape and color, timeline cell nodes and the node line indicate the state and status of timeline objects.

Past objects are indicated by a blue node and blue node line.

Current objects are indicated by a blue cell background, a blue node, and blue node line.

Future objects are indicated by a gray node and gray node line.

*From top to bottom: past tense, current tense, and future tense (image omitted)* <!-- offline: ../../../media/timeline-view-05-e8e8ec6f.png -->

*From top to bottom: past tense, current tense, and future tense*

Icons within the node indicate whether an object is open, in-progress, or completed.

*From top to bottom: start status, completed status, in-progress status, empty status, open status, and end status (image omitted)* <!-- offline: ../../../media/timeline-view-06-5391f30a.png -->

*From top to bottom: start status, completed status, in-progress status, empty status, open status, and end status*

## Adaptive Design

### Mobile

Because of the smaller real estate on mobile, the titles, descriptions and supporting texts within the timeline cell may be truncated. The timeline view may also share the screen with another content type such as a map view. Therefore, the bottom sheet can be used to display the timeline view.

*Timeline view (left) and timeline bottom sheet (right) on mobile (image omitted)* <!-- offline: ../../../media/timeline-view-07-60eae1a5.png -->

*Timeline view (left) and timeline bottom sheet (right) on mobile*

### Tablet

The timeline view can fit on tablet in different ways. If the timeline is the only content on the screen, it will be center-aligned. However, if the timeline shares the screen with other content, a side sheet can be used to display the timeline.

*Timeline view (left) and timeline side sheet (right) on tablet (image omitted)* <!-- offline: ../../../media/timeline-view-08-4167a8ed.png -->

*Timeline view (left) and timeline side sheet (right) on tablet*

## Resources

Development: [TimelineView](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/timeline.html)

SAP Fiori for iOS: [Timeline](https://www.sap.com/design-system/fiori-design-ios/components/timeline/timeline-view)

Related Components/Patterns: [Object Cell](../list-view-cells/object-cell.md)
