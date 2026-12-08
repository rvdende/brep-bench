// The brep-bench runner for Aetheris (https://github.com/yuechen-li-dev/Aetheris).
//
//     brep-bench-aetheris CASE OUT.stl [OUT.step]
//     brep-bench-aetheris --version
//
// An Aetheris part is a Firmament source, so each case is one: `cases/boolean/napkin_ring.firmament`
// builds `boolean/napkin-ring` the way Aetheris's users write a part. The runner compiles it with
// Aetheris's own compiler (`FirmamentBuildAndExport`, the route `aetheris measure` takes), reads the
// exact AP242 body it exports back in, and meshes that body with Aetheris's own STL route
// (SurfaceMeshIR, the route `aetheris mesh` takes), finely.
//
// Given OUT.step, the runner also writes that exported AP242 text to it, as
// `aetheris build part.firmament --out part.step` writes it. Aetheris's own STEP writer
// (Step242Exporter) runs inside the compiler, so the text is there whether or not it is asked for,
// and a body it cannot write is no body at all: the compiler refuses the case. So there is no
// separate STEP refusal to report.
//
// Given OUT.step, the STEP is the whole answer: the runner compiles the part, writes its STEP, and
// reads nothing back and meshes nothing (OUT.stl is not written).
//
// Aetheris has exact volumes for only a few families of body, and no exact area: its general mass
// properties are integrated over a display tessellation, and it says so. So the runner answers
// `"measured": "mesh"` and the harness measures the triangles.
//
// A parameterized case marks its source as a standalone model template. The runner specializes it
// through Firmament's typed template binder, with BREP_BENCH_PARAMS as arguments or with the
// template's own public-instance defaults when run by hand.

// A case Firmament cannot express is a file of comments only, saying why: the runner answers the
// paragraph that begins `Refused:` as the refusal, in its own words. A source the compiler declines (an unsupported feature, an unadmitted
// combination) is refused in Aetheris's own words. A diagnostic that the source itself is wrong (it
// does not parse, or names an unknown field) is a fault of the implementation, not a refusal: the
// runner prints it and exits non-zero, so the harness records a crash.
using System.Reflection;
using System.Runtime.InteropServices;
using System.Text;
using System.Text.Encodings.Web;
using System.Text.Json;
using System.Text.RegularExpressions;
using Aetheris.Kernel.Core.Brep;
using Aetheris.Kernel.Core.Brep.Tessellation;
using Aetheris.Kernel.Core.Geometry;
using Aetheris.Kernel.Core.Step242;
using Aetheris.Kernel.Core.Topology;
using Aetheris.Kernel.Firmament;
using Aetheris.Kernel.Firmament.Assembly;
using Aetheris.Kernel.Firmament.FirmamentV2;
using Aetheris.SheetMetal;

static class Runner
{
    // Fine enough that the harness's measures of the triangles meet 1e-3 (SPEC.md).
    static readonly SurfaceMeshPolicy Policy = SurfaceMeshPolicy.FromDisplayOptions(
        DisplayTessellationOptions.Default with { ChordTolerance = 0.002, AngularToleranceRadians = Math.PI / 90, MaximumSegments = 1024 });

    // Diagnostics that say the source is wrong, not that Aetheris declines it.
    static readonly Regex AuthoringFault = new(
        "parse|syntax|unknown|unexpected|malformed|unit-mismatch|missing-field|missing-required|field-required|"
        + "field-value-invalid|duplicate|identity-collision",
        RegexOptions.IgnoreCase | RegexOptions.CultureInvariant);

    // refusals are Aetheris's words: keep their quotes and brackets readable
    static readonly JsonWriterOptions Json = new() { Encoder = JavaScriptEncoder.UnsafeRelaxedJsonEscaping };

    /// A reply, written field by field: the runner is compiled ahead of time (Native AOT), where
    /// reflection-based serialization is off.
    static string Reply(Action<Utf8JsonWriter> write)
    {
        using var stream = new MemoryStream();
        using (var writer = new Utf8JsonWriter(stream, Json))
        {
            writer.WriteStartObject();
            write(writer);
            writer.WriteEndObject();
        }
        return Encoding.UTF8.GetString(stream.ToArray());
    }

    sealed class Refused(string why) : Exception(why);
    sealed class Fault(string what) : Exception(what);

    // the executable's directory (a native runner has no assembly location)
    static string Root => Path.GetFullPath(AppContext.BaseDirectory);

    /// The source of `id`: `cases/<category>/<name_snake>.firmament`, beside the project.
    static string? SourceOf(string id)
    {
        var slash = id.IndexOf('/');
        if (slash < 0) return null;
        // the runner is published to bin/aot/, two below the project
        var project = Path.GetFullPath(Path.Combine(Root, "..", ".."));
        var path = Path.Combine(project, "cases", id[..slash], id[(slash + 1)..].Replace('-', '_') + ".firmament");
        return File.Exists(path) ? path : null;
    }

    static string Kind(SurfaceGeometryKind kind) => kind switch
    {
        SurfaceGeometryKind.Plane => "plane",
        SurfaceGeometryKind.Cylinder => "cylinder",
        SurfaceGeometryKind.Cone => "cone",
        SurfaceGeometryKind.Sphere => "sphere",
        SurfaceGeometryKind.Torus => "torus",
        SurfaceGeometryKind.BSplineSurfaceWithKnots => "bspline",
        _ => "other",
    };

    /// The source's code, without its comments: empty for a file that only refuses.
    static string Code(string source) =>
        string.Join("\n", source.Split('\n').Select(l => l.Trim()).Where(l => l.Length > 0 && !l.StartsWith("//")));

    /// The paragraph of comments that begins `Refused:`, without it: why a file that only refuses
    /// refuses.
    static string Refusal(string source)
    {
        var lines = source.Split('\n').Select(l => l.Trim().TrimStart('/').Trim()).ToList();
        var start = lines.FindIndex(l => l.StartsWith("Refused:"));
        if (start < 0) throw new Fault("a file with no code must say why it refuses, in a paragraph beginning `Refused:`");
        var paragraph = lines.Skip(start).TakeWhile(l => l.Length > 0);
        return string.Join(" ", paragraph)["Refused:".Length..].Trim();
    }

    const string TemplateCaseMarker = "// BREPBench: specialize the model template with the case's parameters.";

    static string WithParams(string source)
    {
        var text = Environment.GetEnvironmentVariable("BREP_BENCH_PARAMS");
        if (string.IsNullOrWhiteSpace(text) && !source.StartsWith(TemplateCaseMarker, StringComparison.Ordinal))
            return source;

        var templates = FirmamentTemplateHostBridge.Inspect(source, out var diagnostics);
        if (diagnostics.Count > 0)
            throw Failure(diagnostics.Select(message => (message.Split(':')[0], message)));

        var models = templates.Where(template => template.TargetKind == "Model").ToArray();
        if (models.Length != 1)
            throw new Fault("A parameterized case needs one Firmament model template.");
        var model = models[0];
        var parameters = model.Parameters.ToDictionary(
            parameter => JsonNamingPolicy.SnakeCaseLower.ConvertName(parameter.Name), StringComparer.Ordinal);
        var arguments = new Dictionary<string, FirmamentHostArgument>(StringComparer.Ordinal);
        if (!string.IsNullOrWhiteSpace(text))
        {
            using var given = JsonDocument.Parse(text);
            if (given.RootElement.ValueKind != JsonValueKind.Object)
                throw new Fault("BREP_BENCH_PARAMS must be an object of numbers.");
            foreach (var number in given.RootElement.EnumerateObject())
            {
                if (!parameters.TryGetValue(number.Name, out var parameter))
                    throw new Fault($"Unknown parameter: {number.Name}.");
                if (number.Value.ValueKind != JsonValueKind.Number
                    || !number.Value.TryGetDouble(out var value) || !double.IsFinite(value))
                    throw new Fault($"Parameter {number.Name} must be a finite number.");
                var unit = parameter.TypeName switch
                {
                    "Length" => "mm",
                    "Angle" => "deg",
                    "Float" => "",
                    _ => throw new Fault($"Unsupported parameter type: {parameter.TypeName}."),
                };
                if (!arguments.TryAdd(parameter.Name, new FirmamentHostArgument(number.Value.GetRawText() + unit)))
                    throw new Fault($"Duplicate parameter: {number.Name}.");
            }
        }

        var expansion = FirmamentTemplateHostBridge.Expand(source, model.Name, "BenchPart", arguments, out diagnostics);
        return expansion?.ExpandedSource
            ?? throw Failure(diagnostics.Select(message => (message.Split(':')[0], message)));
    }

    static string Build(string path, string output, string? step)
    {
        var source = File.ReadAllText(path);
        if (Code(source).Length == 0) throw new Refused(Refusal(source));
        source = WithParams(source);
        var assembly = FirmamentLanguageAnalysisService.HasAssemblyRoot(source, path);
        if (assembly && step is null)
            throw new Refused("Assembly output requires STEP to preserve AP242 product structure.");
        var stepText = assembly ? CompileAssemblyStep(path) : CompileStep(source, path);
        // a STEP asked for is the whole answer (SPEC.md, "A runner"): written, and nothing meshed
        if (step is not null)
        {
            File.WriteAllText(step, stepText, new UTF8Encoding(false));
            return Reply(w => w.WriteString("status", "ok"));
        }
        // the body Aetheris exports, read back by its own importer: what `aetheris measure` measures
        var imported = Step242Importer.ImportBody(stepText);
        if (!imported.IsSuccess || imported.Value is null)
            throw new Refused("the exported body does not import: " + string.Join("; ", imported.Diagnostics.Select(d => d.Message)));
        var body = imported.Value;
        var faces = new SortedDictionary<string, int>(StringComparer.Ordinal);
        foreach (var face in body.Topology.Faces)
        {
            var kind = body.TryGetFaceSurfaceGeometry(face.Id, out var surface) && surface is not null ? Kind(surface.Kind) : "other";
            faces[kind] = faces.GetValueOrDefault(kind) + 1;
        }
        var valid = TopologyGraphValidator.Validate(body.Topology).IsSuccess && BrepBindingValidator.Validate(body).IsSuccess;
        if (!SurfaceMeshIrTessellator.TryBuild(body, Policy, out var document, out var failure)
            || !SurfaceMeshIrValidator.TryValidate(document, out failure))
            throw new Refused("no mesh: " + (failure ?? "SurfaceMeshIR does not support this body"));
        if (!SurfaceMeshIrTessellator.TryLowerToTriangleMesh(document, out var mesh, out var topology))
            throw new Refused(topology.TriangleCount == 0 ? "no mesh: SurfaceMeshIR lowers the body to no triangles"
                : $"no closed mesh: {topology.CrackCount} cracks, {topology.NonManifoldEdgeCount} non-manifold edges, "
                + $"{topology.OrientationConflictEdgeCount} edges whose faces disagree in orientation"
                + (topology.IsOutwardOriented ? "" : ", not oriented outward") + (topology.IsConnected ? "" : ", not connected"));
        BinaryStlExporter.Export(output, mesh);
        return Reply(w =>
        {
            w.WriteString("status", "ok");
            w.WriteString("measured", "mesh");
            w.WriteStartObject("faces");
            foreach (var (kind, count) in faces) w.WriteNumber(kind, count);
            w.WriteEndObject();
            w.WriteBoolean("valid", valid);
        });
    }

    static string CompileStep(string source, string path)
    {
        if (SheetMetalFirmament.LooksLikeSheetMetal(source))
        {
            var sheet = SheetMetalFirmament.Compile(source, path);
            if (!sheet.IsSuccess || sheet.Part?.FormedBody is not { } body)
                throw Failure(sheet.Diagnostics.Select(diagnostic => (diagnostic.Code, diagnostic.Message)));
            var exported = Step242Exporter.ExportBody(body, new Step242ExportOptions
            {
                BrepExportPreflightMode = BrepExportPreflightMode.Enforce,
                ProductName = sheet.Spec?.Name ?? "SheetMetalPart",
            });
            if (!exported.IsSuccess)
                throw new Refused(string.Join("; ", exported.Diagnostics.Select(diagnostic => diagnostic.Message)));
            return exported.Value;
        }

        var built = FirmamentBuildAndExport.CompileForMeasurement(source, Path.GetDirectoryName(path));
        if (!built.IsSuccess)
        {
            var errors = built.Diagnostics.Where(d => d.Severity == Aetheris.Kernel.Core.Diagnostics.KernelDiagnosticSeverity.Error).ToArray();
            throw Failure((errors.Length > 0 ? errors : built.Diagnostics)
                .Select(diagnostic => (diagnostic.Message.Split(':')[0], diagnostic.Message)));
        }
        return built.Value.StepText;
    }

    static string CompileAssemblyStep(string path)
    {
        var compilation = new AssemblyM1Pipeline().CompileFile(path);
        if (!compilation.IsSuccess)
        {
            var errors = compilation.Diagnostics.Where(d => d.Severity == AssemblyDiagnosticSeverity.Error).ToArray();
            throw Failure((errors.Length > 0 ? errors.AsEnumerable() : compilation.Diagnostics)
                .Select(diagnostic => (diagnostic.Code, diagnostic.Message)));
        }

        // The STEP grader measures each solid entity once. Export each resolved part in world
        // coordinates so repeated definitions contribute at every actual placement.
        var ir = compilation.Ir!;
        var worldBodies = compilation.Geometry!.InstanceBodies;
        var identity = AssemblyTransform.Identity.Matrix;
        var definitions = new List<Step242AssemblyDefinition>(worldBodies.Count);
        var occurrences = new List<Step242AssemblyOccurrence>(worldBodies.Count + 1)
        {
            new(ir.RootInstanceStableId, ir.Name, null, null, identity),
        };
        foreach (var part in ir.Instances.Where(item => item.Kind == AssemblyInstanceKind.Part)
                     .OrderBy(item => item.StableId, StringComparer.Ordinal))
        {
            if (!worldBodies.TryGetValue(part.StableId, out var body))
                throw new Refused($"Assembly part '{part.Path}' has no resolved geometry.");
            var definitionId = "placed:" + part.StableId;
            definitions.Add(new(definitionId, part.Path.ToString(), body));
            occurrences.Add(new(part.StableId, part.Path.Segments.Last(), ir.RootInstanceStableId, definitionId, identity));
        }
        var exported = Step242AssemblyExporter.Export(new(ir.Name, ir.RootInstanceStableId, definitions, occurrences));
        if (!exported.IsSuccess)
            throw new Refused(string.Join("; ", exported.Diagnostics.Select(diagnostic => diagnostic.Message)));
        return exported.Value;
    }

    static Exception Failure(IEnumerable<(string Code, string Message)> diagnostics)
    {
        var messages = diagnostics.ToArray();
        var text = string.Join("; ", messages.Select(diagnostic => diagnostic.Message));
        return messages.Any(diagnostic => AuthoringFault.IsMatch(diagnostic.Code)) ? new Fault(text) : new Refused(text);
    }

    [DllImport("libc.so.6", EntryPoint = "raise")]
    static extern int RaiseOnLinux(int signal);

    [DllImport("libSystem.dylib", EntryPoint = "raise")]
    static extern int RaiseOnMac(int signal);

    // Under the harness (`BREP_BENCH_WARM` set; SPEC.md, "A runner"), stops the runner until the
    // harness continues it: once it has loaded and found its case, and once it has answered, so that
    // the harness times the kernel alone, between the two.
    static void Pause()
    {
        if (Environment.GetEnvironmentVariable("BREP_BENCH_WARM") is null)
            return;
        Console.Out.Flush();
        if (OperatingSystem.IsLinux())
            RaiseOnLinux(19); // SIGSTOP
        else if (OperatingSystem.IsMacOS())
            RaiseOnMac(17); // SIGSTOP
    }

    // The reply with the kernel's own time added to it, `seconds`, by the runner's own clock (SPEC.md,
    // "A runner"): from the runner's first pause's end (`since`) until the kernel has answered, its
    // solid built and written or its refusal in hand (the clock is stopped there). The harness
    // times the same between the two pauses, but a process stopped and continued costs
    // microseconds that are not the kernel's.
    static string Timed(string reply, System.Diagnostics.Stopwatch since)
    {
        var seconds = since.Elapsed.TotalSeconds.ToString("R", System.Globalization.CultureInfo.InvariantCulture);
        return reply.EndsWith('}') ? $"{reply[..^1]},\"seconds\":{seconds}}}" : reply;
    }

    static int Main(string[] args)
    {
        if (args is ["--version"])
        {
            var kernel = typeof(FirmamentBuildAndExport).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()?.InformationalVersion;
            var commit = typeof(Runner).Assembly.GetCustomAttributes<AssemblyMetadataAttribute>()
                .FirstOrDefault(a => a.Key == "AetherisCommit")?.Value;
            Console.WriteLine($"Aetheris {kernel?.Split('+')[0] ?? "unknown"} at {commit?[..12] ?? "unknown"} (runner 0.2.0, native)");
            return 0;
        }
        if (args.Length > 3 || args is not [var id, var output, ..])
        {
            Console.Error.WriteLine("usage: brep-bench-aetheris CASE OUT.stl [OUT.step] | --version");
            return 2;
        }
        if (SourceOf(id) is not { } path)
        {
            Console.Error.WriteLine($"no implementation of `{id}`");
            return 2;
        }
        Pause();
        var since = System.Diagnostics.Stopwatch.StartNew();
        try
        {
            var built = Build(path, output, args is [_, _, var step] ? step : null);
            since.Stop();
            Console.WriteLine(Timed(built, since));
        }
        catch (Refused refused)
        {
            since.Stop();
            Console.WriteLine(Timed(Reply(w => { w.WriteString("status", "refused"); w.WriteString("reason", refused.Message); }), since));
        }
        catch (JsonException exception)
        {
            Console.Error.WriteLine($"Invalid BREP_BENCH_PARAMS: {exception.Message}");
            return 1;
        }
        catch (Fault fault)
        {
            Console.Error.WriteLine(fault.Message);
            return 1;
        }
        Pause();
        return 0;
    }
}
