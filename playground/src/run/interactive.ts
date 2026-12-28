// Run inside the same isolated Python WASI guest. The runner strips its input
// event frames from stderr and preserves program stdout for comparison.
export const interactivePython = String.raw`
import ast
import builtins
import json
import sys

source, supplied, event_prefix = sys.argv[1], int(sys.argv[2]), sys.argv[3]
tree = ast.parse(source, "<program>")
read = builtins.input
count = 0

class AwaitingInput(BaseException):
    pass

def literal_prompt(statement):
    if not isinstance(statement, (ast.Assign, ast.AnnAssign, ast.Expr)):
        return None
    call = statement.value
    if (isinstance(call, ast.Call) and isinstance(call.func, ast.Name)
            and call.func.id == "int" and len(call.args) == 1 and not call.keywords):
        call = call.args[0]
    if (not isinstance(call, ast.Call) or not isinstance(call.func, ast.Name)
            or call.func.id != "input" or call.keywords):
        return None
    if not call.args:
        return ""
    if (len(call.args) == 1 and isinstance(call.args[0], ast.Constant)
            and isinstance(call.args[0].value, str)):
        return call.args[0].value
    return None

# Group only consecutive, direct reads in the same suite. Calls in expressions,
# conditional branches and after output are discovered as execution reaches them.
following = {}
for node in ast.walk(tree):
    for _, suite in ast.iter_fields(node):
        if not isinstance(suite, list) or not suite or not isinstance(suite[0], ast.stmt):
            continue
        prompts = []
        for statement in reversed(suite):
            prompt = literal_prompt(statement)
            if prompt is None:
                prompts = []
                continue
            following[statement.lineno] = prompts[:]
            prompts = [prompt] + prompts[:7]

def report(event):
    sys.stderr.write(event_prefix + json.dumps(event) + "\n")
    sys.stderr.flush()

def interactive_input(prompt="", /):
    global count
    prompt = str(prompt)
    sys.stdout.flush()
    if count == supplied:
        line = sys._getframe(1).f_lineno
        report({"prompts": [prompt] + following.get(line, [])})
        raise AwaitingInput()
    print(prompt, end="", flush=True)
    value = read()
    report({"answer": value})
    count += 1
    return value

builtins.input = interactive_input
try:
    exec(compile(tree, "<program>", "exec"), {"__name__": "__main__"})
except AwaitingInput:
    pass
`;
