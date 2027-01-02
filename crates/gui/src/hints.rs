//! Explains every setting in words that need no knowledge of the algorithm.

pub const WORDS: &str = "The words that draw the picture, used in turn. Each line can also be \
    a phrase.\n\nShort words fit in more places than long ones, so they appear more often. \
    \"Balance words\" under Advanced changes that.";

pub const BALANCE: &str = "Sets how often each word appears compared to the others. \
    The numbers 7 and 3 mean the same as 70 and 30.\n\n\
    The smallest words fill gaps with whatever fits, so that the picture stays complete. \
    If the words differ much in length, short ones can therefore still appear more often.";

pub const FONT: &str = "Click to choose a TTF or OTF file, or drop one onto the window.\n\n\
    Bold fonts cover more of the background and make the picture stronger.";

pub const MODE: &str = "Grey draws in shades of grey. Color uses the colors of the photo. \
    Photos with colors start in color, until you choose a mode yourself.";

pub const BACKGROUND: &str = "The color behind the words. Parts of the photo that look like it \
    stay empty.\n\nBlack suits dark photos, white suits bright ones and saves ink.";

pub const BRIGHTEN: &str = "The gaps between letters make the picture look weaker than the \
    photo. This makes up for it with stronger colors.\n\nHigher: more contrast.\n\
    Lower: closer to the colors of the photo.";

pub const DETAIL: &str = "How finely the words follow the shapes of the photo.\n\n\
    Higher: more and smaller words, sharper shapes, but a slower render and a larger image.\n\
    Lower: fewer words, quick to draw.\n\nLarge photos may not reach the highest values.";

pub const LARGEST_WORD: &str = "Font size of the first words, compared to the height of the \
    image.\n\nHigher: large words stand out in even areas such as the sky.\n\
    Lower: all words have a similar size.";

pub const SMALLEST_WORD: &str = "Font size at which drawing stops. It is measured on the \
    enlarged photo, so more detail makes these words smaller.\n\n\
    Higher: every word is easy to read, but fine shapes are lost.\n\
    Lower: small gaps are filled too.";

pub const IMAGE_SIZE: &str = "Size of the saved image compared to the photo. Auto follows the \
    detail.\n\nChoose a larger one for printing, up to 400 megapixels. It does not change where \
    the words are. \
    SVG files are sharp at any size.";

pub const SIZE_STEPS: &str = "How much the words shrink from one pass to the next.\n\n\
    Higher: faster, with clear jumps between the sizes.\n\
    Lower: gaps are filled better, but it takes longer.";

pub const CONTRAST: &str = "How much an area must differ from the background to get a word.\n\n\
    Higher: more of the background stays empty.\nLower: faint areas get words too.";

pub const UNEVENNESS_LARGE: &str = "How uneven the photo may be under the largest words. \
    1 allows only plain areas, 10000 almost any. Sizes in between get a value in between.\n\n\
    Higher: more large words, also across edges.\nLower: large words only in calm areas.";

pub const UNEVENNESS_SMALL: &str = "How uneven the photo may be under the smallest words. \
    1 allows only plain areas, 10000 almost any. Sizes in between get a value in between.\n\n\
    Higher: busy areas are filled, but edges get softer.\nLower: busy areas stay empty.";

pub const PHOTO_LIMIT: &str = "Larger photos are refused, because they need much time and \
    memory. Raise the limit if you want to use one anyway.";

pub const PROCESSOR_CORES: &str = "Draws faster. Switch it off to keep the computer free for \
    other work. The picture is the same either way.";

pub const AUTO_RENDER: &str = "On: the image follows every change of a setting at once.\n\
    Off: it changes only when you press Render. Useful for large photos and high detail.";

/// Explains the trade-offs between video and GIF.
pub const ANIMATION_FORMAT: &str = "MP4 is a video for phones and social media. GIF also plays in \
    documents and on simple websites, but has at most 256 colors.";

/// Explains how a portrait fits into a different frame.
pub const ANIMATION_SHAPE: &str = "Shape of the animation. If the photo has another one, the space \
    around the portrait shows the background color, so nothing is cut off.";

/// Describes the word ordering control.
pub const ANIMATION_STYLE: &str = "The order in which the words appear.";

/// Explains when the build-up ends.
pub const ANIMATION_DURATION: &str = "Time until all words are there.";

/// Explains the pause after the build-up.
pub const ANIMATION_HOLD: &str = "How long the finished portrait stays.";

/// Describes the speed and direction of the rewind.
pub const ANIMATION_BOOMERANG: &str = "The words disappear again in reverse order, twice as fast as \
    they came.";

/// Explains the photo transition and its effect on file size.
pub const ANIMATION_REVEAL: &str = "The animation begins with the photo, which fades out while the \
    words appear. This makes GIF files much larger, so MP4 suits it better.";

/// Explains camera movement and why the dialog limits it to video.
pub const ANIMATION_ZOOM: &str = "The animation begins close to a large word and moves away until \
    the whole portrait is visible. Files get larger and take longer to save. GIF files would \
    become too large to share.";
