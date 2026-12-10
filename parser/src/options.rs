use crate::units::{
    AmountUnit, AngleUnit, CurrencyUnit, CurrentUnit, Dimension, DistanceUnit,
    LuminousIntensityUnit, MassUnit, TemperatureUnit, TimeUnit, UnitBucket as _,
};
use number::number::def::{ComplexElement, ComplexType};
use std::path::Path;

#[derive(Clone, Copy)]
pub struct ParserOptions<'a> {
    pub path: Option<&'a Path>,
    pub units: UnitOptions,
}
#[derive(Clone, Copy, Default)]
pub struct UnitOptions {
    pub time: TimeUnit,
    pub distance: DistanceUnit,
    pub mass: MassUnit,
    pub current: CurrentUnit,
    pub temperature: TemperatureUnit,
    pub amount: AmountUnit,
    pub luminous_intensity: LuminousIntensityUnit,
    pub currency: CurrencyUnit,
    pub angle: AngleUnit,
}
impl<'a> ParserOptions<'a> {
    pub fn new(path: Option<&'a Path>) -> Self {
        Self {
            path,
            units: UnitOptions::default(),
        }
    }
    pub fn get(self, dimension: Dimension, ty: ComplexType) -> Option<ComplexElement> {
        match dimension {
            Dimension::Time => self.units.time.get(self, ty),
            Dimension::Distance => self.units.distance.get(self, ty),
            Dimension::Mass => self.units.mass.get(self, ty),
            Dimension::Current => self.units.current.get(self, ty),
            Dimension::Temperature => self.units.temperature.get(self, ty),
            Dimension::Amount => self.units.amount.get(self, ty),
            Dimension::LuminousIntensity => self.units.luminous_intensity.get(self, ty),
            Dimension::Currency => self.units.currency.get(self, ty),
            Dimension::Angle => self.units.angle.get(self, ty),
        }
    }
}
