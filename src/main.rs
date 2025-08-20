use std::env;

use dicebot_rs::roll;
use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

// Define the event handler
struct Handler;

#[async_trait]
impl EventHandler for Handler {
  // Handle incoming messages
  async fn message(&self, ctx: Context, msg: Message) {
    // Ignore messages from bots
    if msg.author.bot {
      return;
    }

    // Process the message
    let message = msg.content.to_string();
    let mut iterator = message.split_whitespace();
    let command = iterator.next().unwrap();

    // Run the command
    match command {
      "!roll" => {
        let rest: String = iterator.collect();
        println!("Roll '{}'", rest);
        let res = roll(rest);
        println!("Received !roll command from {}", msg.author.name);

        // Send a plain text response
        if let Err(why) = msg.channel_id.say(&ctx.http, res).await {
          eprintln!("Error sending message: {:?}", why);
        }
      }
      "!ping" => {
        println!("Received !ping command from {}", msg.author.name);

        // Send a plain text response
        if let Err(why) = msg.channel_id.say(&ctx.http, "Pong!").await {
          eprintln!("Error sending message: {:?}", why);
        }
      }
      _ => (),
    }
  }

  // Log when the bot is ready
  async fn ready(&self, _: Context, ready: Ready) {
    println!("{} is connected and ready!", ready.user.name);
  }
}

#[tokio::main]
async fn main() {
  // Retrieve the bot token from the environment
  let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");

  // Specify the bot's intents
  let intents = GatewayIntents::GUILD_MESSAGES
    | GatewayIntents::DIRECT_MESSAGES
    | GatewayIntents::MESSAGE_CONTENT;

  // Initialize the bot client
  let mut client = Client::builder(&token, intents)
    .event_handler(Handler)
    .await
    .expect("Error creating client");

  // Start the bot
  if let Err(why) = client.start().await {
    eprintln!("Client error: {:?}", why);
  }
}
