# Gemini Chat CLI with Memory 🤖

A simple yet powerful command-line interface for chatting with Google's Gemini AI, built with Rust. This application maintains conversation context, allowing the AI to remember previous messages in your chat session. So u must try it 🐳🐳🐳🐳

---

## ✨ Features

- **Conversational Memory**: The AI remembers your entire conversation history  
- **Real-time Interaction**: Fast, responsive chat experience  
- **Error Handling**: Robust error management for network and API issues  
- **Simple & Clean**: Minimalist CLI interface focused on the conversation  

---

## 📋 Prerequisites

### Installing Rust

If you haven't installed Rust yet, you'll need to do so first.

#### For Windows, macOS, and Linux:

Visit the official Rust installation page:  
https://www.rust-lang.org/tools/install  

Or run this command in your terminal:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```
After installasion, verify by running

```bash
rustc --version
cargo --version
```

## 🔑 Getting a Gemini API Key

1. Visit Google AI Studio
2. Sign in with your Google account
3. Click "Create API Key"
4. Copy your API key for later use

then put it on ur 

```bash
.env
```

## 📦 Project Structure 

```bash
gemini_cli/
├── src/
│   ├── main.rs          # Main application logic
│   └── message.rs       # Message struct and helper functions
├── Cargo.toml           # Project dependencies
├── .env                 # API key configuration (create this)
└── README.md
```
## 🎯 Usage

Build and run the application

```bash
cargo run
```

# and enjoy ur conversesion as usual :V
version 1.0.0

# License
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

this project is under [MIT License](LICENSE).

# 🙏 Arknowledge
- Buidl With [Rust](https://rust-lang.org/)
- Powered by [Google Gemini AI](https://gemini.google.com/app)

