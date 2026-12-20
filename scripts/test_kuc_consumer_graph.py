from copy import deepcopy
import unittest

from kuc_consumer_graph import CONSUMERS, CRATES_IO, consumer_tree


def package(name):
    return {"id": name, "name": name, "version": "1.2.3", "source": None}


def node(name, dependencies):
    return {"id": name, "features": [], "deps": [
        {"pkg": dep, "dep_kinds": [{"kind": None}]} for dep in dependencies
    ]}


class ConsumerBoundaryTest(unittest.TestCase):
    def setUp(self):
        kuc = "katana-ui-core"
        packages = [package(name) for name in (*CONSUMERS, kuc, "raster")]
        packages[2]["source"] = CRATES_IO
        nodes = [node(name, [kuc]) for name in CONSUMERS]
        nodes.extend([node(kuc, ["raster"]), node("raster", [])])
        nodes[2]["features"] = ["raster-host"]
        self.graph = {"packages": packages, "workspace_members": list(CONSUMERS), "resolve": {"nodes": nodes}}

    def test_only_resolved_dependencies_are_reported_without_source_paths(self):
        self.graph["packages"].append(package("egui"))
        self.assertEqual(list(consumer_tree(self.graph, "1.2.3")), ["katana-ui-core v1.2.3", "raster v1.2.3"])
        self.graph["resolve"]["nodes"].extend([node("egui", [])])
        self.graph["resolve"]["nodes"][3] = node("raster", ["egui"])
        self.assertIn("egui v1.2.3", list(consumer_tree(self.graph, "1.2.3")))

    def test_registry_identity_is_required(self):
        for source in [None, "git+https://example.org/ui", "registry+https://example.org/other"]:
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, "registry"):
                self.graph["packages"][2]["source"] = source
                list(consumer_tree(self.graph, "1.2.3"))

    def test_mismatched_or_duplicate_version_is_rejected(self):
        with self.assertRaisesRegex(ValueError, "registry"):
            list(consumer_tree(self.graph, "1.2.4"))
        self.graph["packages"].append(dict(package("katana-ui-core"), id="another"))
        with self.assertRaisesRegex(ValueError, "registry"):
            list(consumer_tree(self.graph, "1.2.3"))

    def test_feature_must_be_enabled(self):
        self.graph["resolve"]["nodes"][2]["features"].clear()
        with self.assertRaisesRegex(ValueError, "raster-host"):
            list(consumer_tree(self.graph, "1.2.3"))

    def test_both_consumers_must_depend_directly_on_the_same_artifact(self):
        for index, consumer in enumerate(CONSUMERS):
            for dependencies in [[], [{"pkg": "katana-ui-core", "dep_kinds": [{"kind": "dev"}]}]]:
                with self.subTest(consumer=consumer, deps=dependencies), self.assertRaisesRegex(ValueError, consumer):
                    graph = deepcopy(self.graph)
                    graph["resolve"]["nodes"][index]["deps"] = dependencies
                    list(consumer_tree(graph, "1.2.3"))
