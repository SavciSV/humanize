# humanize

A stupid, almost useless command-line utility, that takes input as a number, and returns a human-readable version of this number.

## Example

Now you have a number in kibibytes that is for example `35128462KiB`, and you wanna know how many Mibibytes/Gibibytes/Tebibytes or whatever is close to this value is it.

So you will divide it by 1024 to see if it would fit as Mibibytes, `35128462 / 1024 = 34305.13867` which is still a big number and has a big fraction value that you likely don't need.

So you drop the fraction and divide `34305` again by 1024 to see how much is it as Gibibytes, `34305 / 1024 = 33.50097656` which is what we need, we just drop most of the fraction leaving only one digit, so the number we need is `33.5GiB`.

But see that we took many steps, in some cases we would take even more, we're not sure, and it gets annoying.

So with this tool you could just:

```bash
$ humanize 35128462K
33.5GiB
```

Which took us only one step, and that's just it, just a simple tool.
