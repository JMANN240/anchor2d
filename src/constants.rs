use crate::{Anchor2D, HorizontalAnchor, VerticalAnchor, VerticalAnchorContext, VerticalAnchorValue};

/// Left Graphics Top
pub const LGT: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Left,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Graphics,
        value: VerticalAnchorValue::Top,
    },
};

/// Left Math Top
pub const LMT: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Left,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Math,
        value: VerticalAnchorValue::Top,
    },
};

/// Center Graphics Top
pub const CGT: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Center,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Graphics,
        value: VerticalAnchorValue::Top,
    },
};

/// Center Math Top
pub const CMT: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Center,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Math,
        value: VerticalAnchorValue::Top,
    },
};

/// Right Graphics Top
pub const RGT: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Right,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Graphics,
        value: VerticalAnchorValue::Top,
    },
};

/// Right Math Top
pub const RMT: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Right,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Math,
        value: VerticalAnchorValue::Top,
    },
};

/// Left Graphics Center
pub const LGC: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Left,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Graphics,
        value: VerticalAnchorValue::Center,
    },
};

/// Left Math Center
pub const LMC: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Left,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Math,
        value: VerticalAnchorValue::Center,
    },
};

/// Center Graphics Center
pub const CGC: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Center,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Graphics,
        value: VerticalAnchorValue::Center,
    },
};

/// Center Math Center
pub const CMC: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Center,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Math,
        value: VerticalAnchorValue::Center,
    },
};

/// Right Graphics Center
pub const RGC: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Right,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Graphics,
        value: VerticalAnchorValue::Center,
    },
};

/// Right Math Center
pub const RMC: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Right,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Math,
        value: VerticalAnchorValue::Center,
    },
};

/// Left Graphics Bottom
pub const LGB: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Left,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Graphics,
        value: VerticalAnchorValue::Bottom,
    },
};

/// Left Math Bottom
pub const LMB: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Left,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Math,
        value: VerticalAnchorValue::Bottom,
    },
};

/// Center Graphics Bottom
pub const CGB: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Center,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Graphics,
        value: VerticalAnchorValue::Bottom,
    },
};

/// Center Math Bottom
pub const CMB: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Center,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Math,
        value: VerticalAnchorValue::Bottom,
    },
};

/// Right Graphics Bottom
pub const RGB: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Right,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Graphics,
        value: VerticalAnchorValue::Bottom,
    },
};

/// Right Math Bottom
pub const RMB: Anchor2D = Anchor2D {
    horizontal: HorizontalAnchor::Right,
    vertical: VerticalAnchor {
        context: VerticalAnchorContext::Math,
        value: VerticalAnchorValue::Bottom,
    },
};
