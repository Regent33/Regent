# Security policy

Regent runs commands on your computer, keeps your API keys, and can receive messages from chat apps.
We take security reports seriously.

## Report a problem

Please report it **privately**. Don't open a public issue for something that can be misused.

1. On GitHub, open this repository's **Security** tab and choose **Report a vulnerability**.
2. If you don't see that button, send an admin on [Discord](https://discord.gg/dM3ZjUbgHs) a private
   message that you have a security report. Leave the details out until they reply.

It helps us if you say:

- which version you use (`regent --version`) and which system
- what you did, step by step, and what happened
- what someone could do with it

Take your API keys, names and private chats out first. `regent debug` makes a report that leaves keys
out, but read it before you send it.

You'll get an answer within a few days. The fix comes with the next release, and we'll name you if
you want.

## Which versions get fixes

Regent is in beta. Only the [latest release](https://github.com/Regent33/Regent/releases/latest)
gets fixes.

## What counts as a security problem

- Regent does something without the question it should have asked.
- A web page, file, email or chat message makes Regent act against your wishes.
- A command gets out of the sandbox, or reaches files outside the folders Regent may use.
- An API key or a sign-in shows up in a log, a report, a chat or a program that Regent started.
- A false message passes a chat app's signature check, or a guest does what only you may do.
- An install, update or uninstall runs a file it should have refused.

These are not security problems by themselves, though we still like to hear about them:

- A wrong or misleading answer from the model.
- Something Regent did after you said yes, turned on Auto mode or turned off the sandbox.
- A program that already runs under your own user account and reads what you can read.

## How Regent protects you

| Protection | What it does | When you install |
|---|---|---|
| Asking first | Deleting files, dangerous commands, clicking and typing on your screen, and what connectors do wait for your yes. No answer means no. | on |
| Text from outside | After Regent has read a web page, an email, a guest's message or someone else's file, the riskiest steps ask you even in Auto mode. Spending money always asks. | on |
| Sandbox | Commands can work in your project but can't change your other files or open your keys. If no sandbox is available, the command is refused. | on |
| Chat apps | Nobody can use Regent from a chat app until you let them in. Guests can chat, but they can't run commands or see your screen. A recorded message can't be sent again. | on |
| Keys | Hidden in logs, reports and what a command prints, kept away from the programs Regent starts, and sent only to the service they belong to. | on |
| Sign-ins | ChatGPT and connector sign-ins lie in your computer's key store, locked with a second key in Regent's own folder. A command in the sandbox can't open them. Signing out makes them worthless everywhere at once. | on |
| Locked keys | `regent keys lock` locks your saved keys with Windows, your Mac's Keychain or your Linux keyring. | off |
| Downloads | The install script and the updater refuse a file that doesn't match its published SHA-256. | on |

More detail: [where commands run](docs/architecture-design/README.md#where-commands-run) and
[the sandbox](docs/others/SANDBOXING.md).

## What Regent can't promise

- **Releases aren't signed yet.** The checksum comes from the same GitHub release as the file. It
  catches a broken download, but not someone who can change the release itself.
- **Keys are saved as plain text until you lock them.** Locking doesn't stop a program that already
  runs as you.
- **A page can still fool the model** into a wrong answer.
- **Files in the folder you work in count as yours,** also when somebody else wrote them. Only what
  lies in Downloads, is attached to a chat, or is marked as coming from the internet is treated as text
  from outside. Look into a stranger's project before you let Regent work in it.
- **Two ways in go unnoticed.** Regent can't tell when a script prints a downloaded file, and after a picture he
  still starts programs without asking.
- **A job that runs alone has nobody to ask.** On Windows it starts no programs once it has read a stranger's
  text. If you allow that (`regent sandbox jobs on`), a page it reads can have a script send your files out.
- **On Windows the sandbox can't fully block the network,** and a command in it can end your other
  programs, though not Regent. On macOS and Linux, commands reach only the websites you allowed.
- **On a Mac, two ways lead past that list.** Once you have allowed a website, macOS checks certificates for
  commands, because Go programs such as `gh` can't connect without it. A certificate can name an address that
  macOS then opens, and a harmful command could hide words in one. And if you say yes to local servers
  (`sandbox.local_servers`), commands reach every server on your Mac, such as your own database, not only
  those they started.
- **On a Mac a command can see what your other programs were started with,** and so a key that you hand a program in a variable,
  for example with `export` in a terminal. Apple lets every program of yours ask that, and the sandbox can't forbid it. Regent
  takes his own keys out of there when he starts.
- **A USB stick or memory card is open on Windows.** Most are formatted as exFAT or FAT32, which know
  no file rights, so a command in the sandbox can read and change everything on them. Regent can't
  close that without administrator rights. Take the stick out while Regent works, or format it as NTFS.
- **Only the sign-in files we know are closed.** The list has the common browsers, editors, mail, chat,
  cloud and database programs. Add others under `sandbox.deny_read`. The settings files of Maven,
  Gradle and NuGet stay readable, because builds stop without them: keep passwords out of them.
- **While a command runs on Windows, programs in the folder it works in start with low rights,** also when
  you start them: they can't save their settings then. A minute after the last command that is over. Programs
  anywhere else on your computer are never affected.
- **On Windows a command can delete files in a few places that Windows keeps open for low rights:** `LocalLow` in your
  AppData, where some games keep their saves, and the folder of another chat while that one works. It can't read more or
  change anything there.
- **On Windows a command can ask for logins that other programs saved there,** such as git's. Regent
  asks you first when he sees one try, but a script can hide it.
- **An online model sees what you send it,** including parts of files and your screen when you ask
  about them. With a local model that stays on your computer.

## Check your own setup

```bash
regent security          # what is on, what is off, and what looks unsafe
regent sandbox status    # which sandbox your commands use
regent keys lock         # lock your saved keys
regent auto off          # ask before dangerous steps again
```
