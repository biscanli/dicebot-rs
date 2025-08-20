use dicebot_rs::Data;
use dicebot_rs::help;
use dicebot_rs::roll;
use poise::serenity_prelude as serenity;

#[tokio::main]
async fn main() {
  let token = std::env::var("DISCORD_TOKEN").expect("missing DISCORD_TOKEN");
  let intents = serenity::GatewayIntents::non_privileged();

  let framework = poise::Framework::builder()
    .options(poise::FrameworkOptions {
      commands: vec![roll(), help()],
      ..Default::default()
    })
    .setup(|ctx, _ready, framework| {
      Box::pin(async move {
        poise::builtins::register_globally(ctx, &framework.options().commands).await?;
        Ok(Data {})
      })
    })
    .build();

  let client = serenity::ClientBuilder::new(token, intents)
    .framework(framework)
    .await;

  println!("dicebot-rs is online!");
  client.unwrap().start().await.unwrap();
}
