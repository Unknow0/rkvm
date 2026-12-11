use rkvm_net::abs::{AbsAxis, AbsInfo};
use rkvm_net::bus::BusType;
use rkvm_net::event::Event;
use rkvm_net::key::Key;
use rkvm_net::property::Property;
use rkvm_net::rel::RelAxis;


use async_trait::async_trait;
use std::collections::{HashMap, HashSet};
use std::ffi::CString;
use std::io::Error;

#[async_trait]
pub trait EventWriter {
    async fn event(&mut self, id: usize, event: Event) -> Result<(), Error> ;
}
#[async_trait]
pub trait DeviceWriter: EventWriter {
    async fn create_device(&mut self, id: usize, name: &CString, bus_type: BusType, vendor: u16, product: u16, version: u16, rel: HashSet<RelAxis>, abs: HashMap<AbsAxis, AbsInfo>, keys: HashSet<Key>, properties: HashSet<Property>, delay: Option<i32>, period: Option<i32>) -> Result<(), Error>;
    async fn destroy_device(&mut self, id: usize) -> Result<(), Error>;
}


#[async_trait]
impl<T> EventWriter for Box<T>
where
    T: DeviceWriter + ?Sized + Send,
{
    async fn event(&mut self, id: usize, event: Event) -> Result<(), Error> {
        (**self).event(id, event).await
    }
}
#[async_trait]
impl<T> DeviceWriter for Box<T>
where
    T: DeviceWriter + ?Sized + Send,
{
    async fn create_device(&mut self, id: usize, name: &CString, bus_type: BusType, vendor: u16, product: u16, version: u16, rel: HashSet<RelAxis>, abs: HashMap<AbsAxis, AbsInfo>, keys: HashSet<Key>, properties: HashSet<Property>, delay: Option<i32>, period: Option<i32>) -> Result<(), Error> {
        (**self).create_device(id, name, bus_type, vendor, product, version, rel, abs, keys, properties, delay, period).await
    }
    async fn destroy_device(&mut self, id: usize) -> Result<(), Error> {
        (**self).destroy_device(id).await
    }
}
