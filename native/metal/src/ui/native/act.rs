//! Everything which can be pointed at.
use crate::{
    report::Kind,
    touch::{Fly, trip::View},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Act {
    /// Stops of the trip.
    Line,
    /// Speed-up of time.
    Rate,
    Pause,
    Menu,
    Sound,
    /// Hide or show the instruments.
    Hide,
    Map,
    /// Read the paused trip without changing the selected departure.
    TrainMap,
    Traffic(crate::train_map::Control),
    PreviousCar,
    NextCar,
    Seat,
    View(View),
    Dispatch,
    /// Change between riding and driving.
    Swap,
    Regen,
    Reverser(i8),
    DoorAuto,
    Headlight,
    Foglight,
    CabLamp,
    Wiper,
    Door,
    Ato,
    Brake,
    Neutral,
    Power,
    Emergency,
    Assist,
    SwitchPower,
    SwitchSignal,
    Branch(u8),
    /// Repeat the order of the control room.
    Answer,
    /// The list of what the control room can be asked, one of them, and its
    /// other page.
    Talk,
    Topic(u8),
    TopicPage,
    Resume,
    Restart,
    /// Back before a derailment, and on to its report.
    Rewind,
    Skip,
    /// Held to move the free camera on a touch screen.
    Fly(Fly),
    /// Fly faster or slower from now on.
    Pace(bool),
    ResetCamera,
    Turn,
    /// Hold the screen upright, or lying.
    Hold(bool),
    Exit,
    Help,
    Settings,
    Full,
    CloseStops,
    /// List of the stops, which scrolls.
    Stops,
    /// The sheet to go straight to a station, with this one chosen, and off.
    Stations,
    Halt(u16),
    Go,
    /// Background of a menu.
    Shade,
    /// The menu itself, which scrolls in a low window.
    Board,
    /// What lies around a sheet. As in the page, a click there does not close
    /// it.
    Around,
    /// The buttons which stay at the lower end of a list, with the room around
    /// them. What has been scrolled under it cannot be pressed.
    Foot,
    /// Shares of the brakes and the choice of the car: panels which keep the
    /// pointer from the scene, also between their buttons.
    Brakes,
    Cars,

    // The start screen.
    /// Back to the trip which waits.
    Return,
    /// Go on with the trip that was cut short, or forget it.
    GoOn,
    Forget,
    /// A numbered line.
    Group(u8),
    /// The panel beside the map, which scrolls.
    Aside,
    /// Opens a list of choices.
    Choose(Choice),
    /// The name of a list or of a field of time with the room around it. A
    /// click there gives the keyboard to the control.
    NameOf(Named),
    Way(i8),
    /// The time at which free trips start.
    StartTime,
    StartLive,
    Timetable,
    Ride,
    Drive,
    Plan,
    Find,
    ZoomIn,
    ZoomOut,
    Locate,
    Fit,
    Credit,

    // Sheets.
    /// The sheet itself, which may scroll.
    Sheet,
    CloseSheet,
    Query,
    Results,
    Result(u16),
    Free,
    TrainTime,
    Chart,
    Trains,
    Train(u16),
    SceneTime,
    Weather(u8),
    Toggle(Toggle),
    Slide(Bar),
    /// The sizes of the controls as they come with the app.
    PlainSizes,
    Done,
    Sources,
    Privacy,
    /// Tell of a problem or a difference, in the browser.
    Report(Kind),
    /// The same from the pause. The settings open above it, and what looks for
    /// their button must not find this one.
    Tell(Kind),
    /// The sheet for names and marks, and its fields.
    Names,
    Word(Word),
    /// Choose a picture for this place, or take it away.
    Mark(u8),
    NoMark(u8),
    /// The operator as it comes with the app.
    Plain,
    /// Presets: another one like this, from a file, to a file, and away.
    Copy,
    Import,
    Export,
    Remove,

    // Lists of choices.
    Options,
    Option(u16),
    CancelLoading,
}
/// A control which offers a list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Choice {
    Region,
    Car,
    Route,
    Station,
    Day,
    Kind,
    Light,
    Quality,
    /// How much smaller the scene is drawn.
    Upscale,
    /// Which way of the lever is power.
    Notch,
    /// How the screen turns with the device.
    Turn,
    Operator,
    Preset,
}
/// A line of text in the sheet for names and marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Word {
    Korean,
    English,
    Preset,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Toggle {
    Terrain,
    Roads,
    Cars,
    Passengers,
    Fps,
    MouseLook,
    /// The mouse up looks down.
    LookFlip,
    /// The picture follows the finger.
    LookAlong,
    Assist,
    Lefty,
    OldChime,
    /// Shade in the corners and gaps.
    Shade,
    /// Shadows of the sun blur with distance.
    SoftShadows,
    /// Light spreads under the skin of people.
    Skin,
    /// Rays of the GPU find more of the shade in the corners.
    Rays,
    /// The scene is mirrored in the floor of a station.
    FloorMirror,
    /// Lights brighter than white.
    Hdr,
    /// The beam of the headlight in the air.
    Shafts,
    /// What moves fast is smeared along its way.
    MotionBlur,
    /// A picture between every two drawn ones.
    Interpolate,
    /// The wipers follow the rain.
    Wipers,
    Captions,
    QuietDerail,
    /// Trains ahead and behind with their signals.
    Trains,
    /// Orders of the control room.
    Radio,
    /// The same as a voice and in writing.
    RadioVoice,
    RadioCaptions,
    /// Failures and other events out of the ordinary.
    Incidents,
    /// When the train has to be where.
    Times,
    /// Readings for developers and reports, apart from the frame counter.
    Debug,
    /// Model individual ballast stones, independently of terrain.
    Ballast3d,
    /// Detail of surrounding trains, independently of traffic and signals.
    DetailedTrains,
}

/// What a slider sets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bar {
    Volume,
    /// How hard it rains or snows.
    Fall,
    /// How loud the radio is.
    Radio,
    /// How far subtitles move up from their usual place.
    Captions,
    /// How large the lever for a finger is, and how high.
    Lever,
    LeverPlace,
    /// How large the buttons to walk and fly are.
    Pad,
    /// How far a finger or the mouse turns the view.
    Look,
}

/// What the click on a name leads to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Named {
    List(Choice),
    StartTime,
    SceneTime,
    Word(Word),
}
