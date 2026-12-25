"""Deterministic dependency planning for trusted package metadata."""
def plan(requested, dependencies):
    visiting, done, result = set(), set(), []
    def visit(name):
        if name in done:
            return
        if name in visiting:
            raise ValueError("dependency cycle: " + name)
        if name not in dependencies:
            raise ValueError("missing package: " + name)
        visiting.add(name)
        for dep in sorted(dependencies[name]):
            visit(dep)
        visiting.remove(name)
        done.add(name)
        result.append(name)
    for name in sorted(requested):
        visit(name)
    return result
