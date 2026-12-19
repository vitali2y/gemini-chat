// Simple Rust CLI chat with Gemini AI (via Interactions API)

use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::{
    env,
    io::{self, Read},
};

#[derive(Serialize)]
struct RequestBody {
    model: String,
    input: String,
}

#[derive(Deserialize)]
struct ResponseBody {
    steps: Vec<Step>,
}

#[derive(Deserialize)]
struct Step {
    #[serde(rename = "type")]
    step_type: String,
    content: Option<Vec<ContentPart>>,
}

#[derive(Deserialize)]
struct ContentPart {
    #[serde(rename = "type")]
    part_type: String,
    text: Option<String>,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = env::var("GEMINI_API_KEY").expect("GEMINI_API_KEY env var not set!");

    let api_url = "https://generativelanguage.googleapis.com/v1beta/interactions";

    let args: Vec<String> = env::args().collect();
    let mut prompt = String::new();

    if args.len() == 2 {
        // prompt as an arg
        prompt = args[1].clone();
    } else {
        // prompt as a stdin pipe
        io::stdin()
            .read_to_string(&mut prompt)
            .expect("failed to read stdin");
    }

    let request_body = RequestBody {
        model: "gemma-4-31b-it".to_string(),
        input: prompt,
    };

    let response = Client::new()
        .post(api_url)
        .header("x-goog-api-key", &api_key)
        .header("Content-Type", "application/json")
        .json(&request_body)
        .send()
        .await?;

    if !response.status().is_success() {
        eprintln!("error: {}", response.status());
        eprintln!("response: {:?}", response.text().await?);
        return Ok(());
    }

    let response_body: ResponseBody = response.json().await?;

    // extractng "model_output" step when Interactions API returns "steps" array
    let mut found_output = false;
    for step in response_body.steps {
        if step.step_type == "model_output" {
            if let Some(contents) = step.content {
                for part in contents {
                    if part.part_type == "text" {
                        if let Some(text) = part.text {
                            println!("{}", text);
                            found_output = true;
                        }
                    }
                }
            }
        }
    }

    if !found_output {
        eprintln!("no response text received");
    }

    Ok(())
}
