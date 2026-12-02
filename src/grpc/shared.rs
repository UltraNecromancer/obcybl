// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
#[derive(Clone, PartialEq, Eq, Hash, ::prost::Message)]
pub struct Socket {
    #[prost(string, tag = "1")]
    pub ip: String,
    #[prost(uint32, tag = "2")]
    pub port: u32,
}
