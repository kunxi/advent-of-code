# A generator for the minizinc model, then pump the input to minizinc
# to get the result
#
# ❯ python factory_boy.py tests/fixtures/day10.txt
# total button pressed: 33

from tempfile import NamedTemporaryFile
import subprocess
import re


def render_array(arr: list[str]):
    return f"[{','.join(arr)}]"


def render_button(button: list[str], len: int) -> str:
    indexes = [int(x) for x in button]
    switches = [0] * len
    for x in indexes:
        switches[x] = 1

    return ", ".join(map(str, switches)) + " |"


def render_buttons(buttons: list[list[str]], len: int) -> str:
    payload = [render_button(button, len) for button in buttons]
    payload[-1] = payload[-1]
    return "\n".join(payload)


def parse_line(line: str) -> str:
    _, rem = line.split(maxsplit=1)
    buttons, voltages = rem.rsplit(maxsplit=1)
    voltages = voltages[1:-1].split(",")
    buttons = [x[1:-1].split(",") for x in buttons.split(" ")]

    return f"""
set of int: BUTTONS = 1..{len(buttons)};
set of int: SWITCHES = 1..{len(voltages)};
array [BUTTONS, SWITCHES] of int: switches = [|
{render_buttons(buttons, len(voltages))}];

array[SWITCHES] of int: volts = {render_array(voltages)};
array[BUTTONS] of var 0..1000: count;

constraint forall(s in SWITCHES) (
   volts[s] = sum(b in BUTTONS)(count[b] * switches[b, s])
);

solve minimize sum(count);
"""


def parse_file(filename: str):
    acc = 0
    with open(filename) as f:
        for index, line in enumerate(f, start=1):
            payload = parse_line(line)
            print(f"Processing line #{index}: {line}")
            with NamedTemporaryFile(
                mode="w+", delete_on_close=False, suffix=".mzn"
            ) as df:
                _ = df.write(payload)
                df.close()

                # spawn process of minizinc
                args = ["minizinc", "--solver", "Gecode", df.name]
                process = subprocess.Popen(args, stdout=subprocess.PIPE)
                stdout, _ = process.communicate()
                result = stdout.decode("utf-8")
                m = re.search(r"count = \[(.+)\]", result)
                if m:
                    acc += sum(map(int, m.group(1).split(",")))
                else:
                    raise ValueError(result)

    print(f"total button pressed: {acc}")


if __name__ == "__main__":
    import sys

    # line 166 does not work with Gecode, but works with or-tools, though or-tools does not work in general?
    # line = "[..#..#....] (0,1,2,5,8,9) (1,4,5,6,7) (0,2,3,4,5,6,8,9) (0,1,3,5,6,8) (2,3,5) (0,1,3,4,5,7,8,9) (0,1,2,3,4,8) (0,1,2,4,7,9) (0,1,3,4,5,6,8,9) (0,1,5,7,8) (0,3,4,9) (1,6) (4,5,6,7) {86,99,36,84,72,95,65,44,71,58}"
    line = "[.##.#..##.] (3,6) (0,1,2,3,4,5,7,9) (0,1,5,6,7,8,9) (1,9) (0,1,3,4,5,6,7) (0,1,2,3,4,5) (1,2,3,4,5,6,7,8) (2,3,5,7,8) (2,3,5,7,9) (0,1,2,3,4,6,9) (4,5,6,7,8) (3,6,7,8,9) {52,67,66,109,49,65,70,66,33,72}"
    print(parse_line(line))
    _ = subprocess.run(["minizinc", "--solvers"])

    # parse_file(sys.argv[1])
