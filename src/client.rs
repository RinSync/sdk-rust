use crate::Event;
use serde::{Deserialize,Serialize};
use reqwest::{Client as HttpClient,StatusCode};
use std::time::Duration;

#[derive(Debug)]
pub enum Error { Invalid, Http(reqwest::Error), Status(StatusCode), Json(serde_json::Error) }
impl From<reqwest::Error> for Error { fn from(e:reqwest::Error)->Self{Self::Http(e)} }
impl From<serde_json::Error> for Error { fn from(e:serde_json::Error)->Self{Self::Json(e)} }
#[derive(Debug,Deserialize)]
pub struct QueuedEvent { pub origin:String,pub id:String,pub envelope:Event }
#[derive(Debug,Serialize)]
pub struct SendMessage { pub installation_id:String,pub community_id:String,pub channel_id:String,pub epoch:u64,pub request_id:String,pub body:String }
#[derive(Debug,Deserialize)]
#[serde(tag="status",rename_all="snake_case")]
pub enum SendReceipt { Created{message_id:String},Queued{event_id:String} }
pub struct BotClient { origin:String,token:String,http:HttpClient }
impl BotClient {
 pub fn new(origin:&str,token:&str)->Result<Self,Error>{
  let u=url::Url::parse(origin).map_err(|_|Error::Invalid)?;
  let valid_token=token.strip_prefix("rsbot_").is_some_and(|s|s.len()==43&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_'||b==b'-'));
  if u.scheme()!="https"||u.host_str().is_none()||!u.username().is_empty()||u.password().is_some()||u.origin().ascii_serialization()!=origin||!valid_token{return Err(Error::Invalid)}
  let http=HttpClient::builder().https_only(true).redirect(reqwest::redirect::Policy::none()).timeout(Duration::from_secs(15)).build()?;
  Ok(Self{origin:origin.into(),token:token.into(),http})
 }
 async fn request(&self,path:&str,data:Option<serde_json::Value>)->Result<(StatusCode,Vec<u8>),Error>{
  let url=format!("{}/api/v1/bot/{}",self.origin,path);
  let req=match data{Some(v)=>self.http.post(url).json(&v),None=>self.http.get(url)};
  let mut res=req.bearer_auth(&self.token).header("Accept","application/json").send().await?;
  let status=res.status();
  if !status.is_success(){return Err(Error::Status(status))}
  let mut body=Vec::new();
  while let Some(chunk)=res.chunk().await?{if body.len()+chunk.len()>2097152{return Err(Error::Invalid)}body.extend_from_slice(&chunk)}
  Ok((status,body))
 }
 pub async fn events(&self,limit:u8)->Result<Vec<QueuedEvent>,Error>{
  if !(1..=50).contains(&limit){return Err(Error::Invalid)}
  let (status,body)=self.request(&format!("events?limit={limit}"),None).await?;
  let items:Vec<QueuedEvent>=serde_json::from_slice(&body)?;
  if status!=StatusCode::OK||items.len()>limit as usize||items.iter().any(|e|!e.envelope.validate()||e.origin!=e.envelope.origin||e.id!=e.envelope.id||e.envelope.audience!=self.origin){return Err(Error::Invalid)}
  Ok(items)
 }
 pub async fn ack(&self,event:&QueuedEvent)->Result<(),Error>{
  let (status,_)=self.request("events/ack",Some(serde_json::json!({"origin":event.origin,"id":event.id}))).await?;
  if status!=StatusCode::NO_CONTENT{return Err(Error::Invalid)}Ok(())
 }
 pub async fn send(&self,action:&SendMessage)->Result<SendReceipt,Error>{
  let (status,body)=self.request("messages",Some(serde_json::to_value(action)?)).await?;
  let result=serde_json::from_slice(&body)?;
  match (&result,status){(SendReceipt::Created{message_id},StatusCode::CREATED) if !message_id.is_empty()=>Ok(result),(SendReceipt::Queued{event_id},StatusCode::ACCEPTED) if !event_id.is_empty()=>Ok(result),_=>Err(Error::Invalid)}
 }
}
