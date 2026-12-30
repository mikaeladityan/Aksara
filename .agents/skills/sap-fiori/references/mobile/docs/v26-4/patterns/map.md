# Map

SAP Fiori for Android 26.4 · [Source](https://www.sap.com/design-system/fiori-design-android/v26-4/patterns/map)

Component: FioriMapView

## Intro

A map displays business objects on a map. It can also be used to show points of interest, optimized routing based on business criteria, and other quantitative location-based data.

*Intro 1 (image omitted)* <!-- offline: ../../media/map-01-2b7d831d.png -->

Map on compact screen (left) and expanded screen (right)

## Usage

**Do**

Use a map if you have a location-based

dataset where the user needs to access tracking

or routing information, monitor business objects,

or visualize relationships between business

objects.

**Don’t**

- Don't use a map when solely providing a map preview within an application.
- Don't use a map for non-location-based objects; use a list instead.
- Don't use a map when the primary goal of a screen is to complete a task, rather than looking at the locations of multiple objects.

## Anatomy

The map consists of a map view, a panel, a toolbar and an “Add” button. The panel may display a list by default, an object detail if an object is selected, or editing controls if the edit mode is active.

**A. Map View**

The map view displays the user’s current location and annotations.

**B. Panel**

The panel displays a variety of content types

**C. Toolbar**

The toolbar contains the actions that allows users to control the map.

**D. "Add" Button**

The “Add” button allows users to access the edit mode and to add a point or a set of points.

*Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-02-8e8d96f0.png -->

*Anatomy of a map*

### Map View

**A. Current Location**

A marker that indicates the user’s

current location. This marker is

composed of a blue dot and a radius

that occurs at regular intervals.

**B. Marker**

A marker is used to represent the

location of one or more business

objects. Use markers to represent

jobs, assets, functional locations, or

workers in the field. If there are many

markers on the map, enable

clustering to simplify the map

interface.

**C. Polylines**

A polyline is a series of points that

represents a linear path. Use

polylines to represent linear assets

such as roads, gas lines or utility

lines. Different polyline types can be

identified by their color and stroke

treatment.

**D. Polygons**

A polygon is a series of points and

paths that represent an enclosed

area. Use polygons to represent

areas such as a construction site or

maintenance area. Different polygon

types can be identified by their color

and stroke treatment.

*Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-03-cdd64d93.png -->

*Map annotation types*

### Map Panel

The map panel displays a variety of content such as an object cell list, an object detail preview, and an edit panel. The following are content types that may be displayed in the panel.

#### List

As the first level of information, the panel should display a list of object cells and filters that allow the user to access the detail preview of the object. When designing a list in the panel, follow the content hierarchy defined below:

**1. Search**

Narrows down the list to matches that are based on the user query. When using the search with the list, use a persistent search on top of the list and make it prominent.

**2. Filter Chips**

Represent values based on time, attribute, and location that filter down the list when selected.

**3. Object Cell List**

Presents all objects in a list format and allows users to scroll through and drill-down to an object’s detail page.

*Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-04-148dfe0b.png -->

*Anatomy of a list*

#### Object Detail

After selecting an object cell from a list or a marker on the map, an object detail preview is displayed. The detail page should follow the section hierarchy defined below:

**1. Object Header**

Contains the object title, a navigation icon as well as an optional object name, a subheading, tags, and menu icons. The title can accommodate up to three lines of text after which the text is truncated.

**2. Directions Button**

Uses Google maps or Esri maps to navigate to an object’s location.

**3. Actions Cell**

Action cells are quick actions that are related to the object and allow users to view details and create or edit an object.

*Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-05-74885cfa.png -->

*Anatomy of object detail*

#### Edit

The edit mode allows users to create and control annotations by setting a single point or series of points. The edit mode can be accessed in two ways: tapping the “Add” button on the map view, or the “Edit” action cell on the object detail preview. The edit mode panel displays the controls for adding, deleting, and reordering points. The edit panel follows the following section hierarchy:

**1. App Bar**

Contains the “Close” icon used to exit the edit mode. The title informs the user that they are in edit mode while the “Save” button allows the user to save their annotations.

**2. Choice Chips**

Represent different types of annotations such as points, polylines, or polygons.

Selecting each one changes the type of annotation that the user is applying to the map.

**3. Reorder Cell**

Displays a point’s precise address or location. To change a cell’s sequence within a list, drag and drop the cell to the desired position on the list. Cells can be deleted from the list by tapping the “Close” icon on the right.

*Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-06-2d7e0edd.png -->

*Anatomy of edit mode*

### Toolbar

Depending on the user’s needs, the toolbar can be a single action or can be made up of several vertically stacked actions. When in edit mode the toolbar can include up to five actions. By default, the toolbar provides the following options:

**A. Settings**

The settings is a dialog modal with a set of controls.

These controls allow users to change the map type, show or hide certain objects on the map, as well as change the units of measurement and the user’s distance.

**B. Map Legend**

Tapping on the map legend provides detailed information about the symbols and visual elements that appear on the map view.

**C. Current Position**

Tapping on the current position readjusts the zoom level to show the user’s current location.

**D. Zoom Extent**

Tapping on the zoom extent readjusts the map zoom level to show all map markers on the screen at once.

*Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-07-22c99ff0.png -->

*Anatomy of map toolbar*

### "Add" Button

The “Add” button allows users to create a point or annotation by going into the create/edit mode.

Tapping on the “Add” button may trigger a menu where the user can select from multiple different object types. If there is only one object type, do not use a menu and simply enable the create/edit mode directly after the users taps on the “Add” button.

*Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-08-d04fdaaa.png -->

*Floating action button on bottom right of map view*

## Behavior and Interaction

A map has several interactions that help the user navigate through and perform certain tasks.

### Map Zoom

Pinch-to-zoom allows the user to increase or decrease the scale of the map.

*Animation · Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-09-8aae4501.gif -->

*Zooming into a map*

### Map Pan

Panning or dragging allows the user to move the map up, down, and sideways without changing the scale of the map.

*Animation · Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-10-4c549f85.gif -->

Panning to navigate around the ma

### Marker Selection

Selecting annotations such as markers, polylines, polygons, displays that object’s detail preview. A selected marker doubles in size from its default size to indicate that the object has been selected. The stroke of selected polylines and polygons doubles in size to indicate that they have been selected.

*Animation · Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-11-f3bb0661.gif -->

Selecting a map marker displays an object detail

### Marker Clustering

Clustering is a way to control the number of markers by grouping when the user zooms out and dispersing when the user is zooms back in. Objects that share one single geometry (location) are displayed as a single marker with a number count. If objects in a cluster are of different types, the marker should be set to a neutral color. If objects in a cluster are of the same type, the marker should reflect the color set for that specific object type.

*Animation · Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-12-65eb9db7.gif -->

Map markers cluster at higher zoom levels

### Panel Dragging

Dragging collapses or expands the panel enabling users to hide or reveal more content. Allow for the top of the panel to be partially visible so that users can expand to half-view.

Users can further expand to full view by dragging up.

*Animation · Anatomy of Sort by multiple criteria (image omitted)* <!-- offline: ../../media/map-13-5f4886a6.gif -->

Revealing or hiding the map panel by dragging

## Adaptive Design

A map has several interactions that help the user navigate through and perform certain tasks.

### Map Settings

Map settings on expanded screens are displayed as a modal dialog. On compact screens, the settings are displayed as a full-screen dialog.

*Map Settings 14 (image omitted)* <!-- offline: ../../media/map-14-53cafd96.png -->

Map settings on compact (left) and expanded screen (right)

### Map Settings

The map panel slides up from the left on expanded screens in landscape mode and up from the bottom in portrait mode. On compact screens, the panel slides up from the bottom of the screen.

*Map Settings 15 (image omitted)* <!-- offline: ../../media/map-15-3d3994b7.png -->

Map panel as a bottom sheet (left) and as a side sheet (right)

### Map Settings

Map settings on expanded screens are displayed as a modal dialog. On compact screens, the settings are displayed as a full-screen dialog.

*Map Settings 16 (image omitted)* <!-- offline: ../../media/map-16-ecf3a760.png -->

Map settings on compact (left) and expanded screen (right)

## Resources

Development: [FioriMapView](https://help.sap.com/doc/f53c64b93e5140918d676b927a3cd65b/Cloud/en-US/docs-en/guides/features/fiori-ui/android/maps.html#components)

SAP Fiori for iOS: [Map](https://www.sap.com/design-system/fiori-design-ios/patterns/map)

Related Components/Patterns: [Search](../components/m3-standard-components/search.md), [Timeline](../components/timeline/timeline-view.md), [Object Header](../components/headers/object-header.md), [Profile Header](../components/headers/profile-header.md), [Chips](../components/input-and-selection/chips.md)
