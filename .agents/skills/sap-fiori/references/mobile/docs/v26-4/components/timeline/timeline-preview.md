# Timeline Preview

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/components/timeline/timeline-preview) · [Usage](https://www.sap.com/design-system/fiori-design-android/v26-4/components/timeline/timeline-preview/usage)

Component: Fiori: TimelinePreviewView

## Intro

The timeline preview gives users a brief glimpse of upcoming objects, events, or recent posts in chronological order using a horizontal timeline.

*Timeline preview on mobile (left) and tablet (right) (image omitted)* <!-- offline: ../../../media/timeline-preview-01-2cbc07df.png -->

*Timeline preview on compact (left) and expanded screen (right)*

## Usage

**Do**

- Use the timeline preview component to display read-only objects and their respective timestamps.
- Use the timeline preview as an overview and allow the user to navigate to the timeline view for details.
- Use the timeline preview component to indicate the status of objects via the nodes and node lines.

**Don't**

- Don’t use the timeline preview to show detailed or extended descriptions of objects.
- Don’t use the timeline preview to show objects or tasks which require direct interactions with them.

## Anatomy

**A. Header**

The header provides an overview of the timeline preview.

**B. Timeline Preview Object**

A timeline preview object is a reduced representation of the timeline view objects. This includes reduced content such as the timestamp, node, and object title.

On mobile devices, the timeline preview displays two timeline preview objects.

On tablets, the timeline preview displays four timeline preview objects.

**C. “See All” Button**

See All (#)” indicates the total number of objects in the timeline view.

**D. Timestamp**

The timestamp displays the time or date of the timeline object. The format can be customized. If the object is current, the timestamp should indicate that the event is occurring “Today”.

**E. Node and Node Line**

The node and the node line indicate the status and the relative tense (past, current, or future) of the object.

**F. Object Title**

The object title provides the name of the object. The title should be succinct but may wrap up to two lines.

*Timeline preview anatomy (image omitted)* <!-- offline: ../../../media/timeline-preview-02-5f88f8f3.png -->

*Timeline preview anatomy*

*Timeline preview anatomy (image omitted)* <!-- offline: ../../../media/timeline-preview-03-313b61df.png -->

*Timeline preview anatomy*

## Behavior and Interaction

The nodes and node lines use color, shape, and icons to indicate the status and tense of the timeline preview object.

Start and end objects have diamond-shaped nodes. They are the first or the last object of the whole timeline preview project.

*From left to right: A past event with start status, a future event with end status (image omitted)* <!-- offline: ../../../media/timeline-preview-04-3e8ddc6e.png -->

*From left to right: A past event with start status, a future event with end status*

All other objects have circle-shaped nodes. For open status, the node is an open circle. For in-progress status, the node contains three ellipses. For completed objects, the node contains a checkmark.

To ensure flexibility, colors and node icons may be customized together according to the user’s needs.

*From left to right: open status, in progress status, completed status (image omitted)* <!-- offline: ../../../media/timeline-preview-05-521ed41e.png -->

*From left to right: open status, in progress status, completed status*

Besides the shape-based node status, colors are used to indicate past, current, and future events.

*From left to right: past tense, current tense, future tense; from top to bottom: start status, end status, open status, in progress status, complete status (image omitted)* <!-- offline: ../../../media/timeline-preview-06-43dced52.png -->

*From left to right: past tense, current tense, future tense; from top to bottom: start status, end status, open status, in progress status, complete status*

The objects in the timeline preview are read-only, and tapping anywhere within the timeline preview navigates the user to the full timeline view.

*Tapping in the timeline preview navigates to timeline view (image omitted)* <!-- offline: ../../../media/timeline-preview-07-817c2640.png -->

*Tapping in the timeline preview navigates to timeline view*

## Adaptive Design

On compact screens, the timeline preview displays two objects.

On expanded screens, the timeline preview displays four objects.

*Timeline preview on mobile (left) and tablet (right) (image omitted)* <!-- offline: ../../../media/timeline-preview-01-2cbc07df.png -->

*Timeline preview on compact screen (left) and expanded screen (right)*

## Resources

Development: [TimelinePreviewView](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/timeline.html)

SAP Fiori for iOS: [Timeline Preview](https://www.sap.com/design-system/fiori-design-ios/components/timeline/timeline-preview)

Related Components/Patterns: [Object Cell](../list-view-cells/object-cell.md)
