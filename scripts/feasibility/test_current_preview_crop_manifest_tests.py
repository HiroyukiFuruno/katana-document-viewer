from test_current_preview_crop_support import verifier, png_image, geometry_document, CurrentPreviewCropTestsBase


class CurrentPreviewCropManifestTests(CurrentPreviewCropTestsBase):
    def test_real_producer_shape_is_verified_without_scores(self) -> None:
        result = self.verify_preserving_inputs()
        self.assertIs(result["provenance_verified"], True)
        self.assertEqual(result["ui_frame_nr"], 1223)
        for category in ("visual", "semantic", "interaction", "performance"):
            self.assertEqual(result[f"{category}_status"], "not_evaluated")

    def test_sha_mismatch_fails(self) -> None:
        self.declaration["sha256"]["crop"] = "f" * 64
        self.write_manifest()
        self.reject("crop SHA-256")

    def test_dimension_mismatch_fails(self) -> None:
        self.crop.write_bytes(png_image(1279, 2400))
        self.refresh_hashes()
        self.write_manifest()
        self.reject("crop dimensions")

    def test_frame_mismatch_fails(self) -> None:
        for key in ("ui_pass_frame_nr", "completed_ui_frame_nr"):
            for value in (1224, 0, -1, True, 1223.0):
                with self.subTest(key=key, value=value):
                    doc = geometry_document()
                    target = doc if key == "ui_pass_frame_nr" else doc["interaction_state"]
                    target[key] = value
                    self.set_geometry(doc)
                    self.reject(key)

    def test_each_interaction_violation_fails(self) -> None:
        for field in verifier.INTERACTION_FIELDS:
            with self.subTest(field=field):
                doc = geometry_document()
                if field == "pointer_inside_content":
                    doc["interaction_state"][field] = True
                elif field == "active_editor_line":
                    doc["interaction_state"][field] = 1
                else:
                    doc["interaction_state"][field] = 1
                self.set_geometry(doc)
                self.reject(field)

    def test_malformed_png_fails(self) -> None:
        self.crop.write_bytes(b"not a png")
        self.refresh_hashes()
        self.write_manifest()
        self.reject("not a PNG")

    def test_missing_manifest_field_fails(self) -> None:
        del self.declaration["dependency_versions"]["KRR"]
        self.write_manifest()
        self.reject("dependency_versions.KRR")

    def test_boolean_is_not_an_integer(self) -> None:
        self.declaration["expected_ui_frame_nr"] = True
        self.write_manifest()
        self.reject("expected_ui_frame_nr must be an integer")

    def test_geometry_contract_mismatch_fails(self) -> None:
        self.declaration["geometry_contract"]["font_scale"] = 3
        self.write_manifest()
        self.reject("geometry_contract.font_scale")

    def test_producer_schema_version_is_required(self) -> None:
        for value in (2, True, 1.0, None):
            with self.subTest(value=value):
                doc = geometry_document()
                doc["schema_version"] = value
                self.set_geometry(doc)
                self.reject("schema_version")
        doc = geometry_document()
        del doc["schema_version"]
        self.set_geometry(doc)
        self.reject("schema_version")

    def test_invented_geometry_wrapper_is_rejected(self) -> None:
        doc = geometry_document()
        wrapped = {"geometry": doc, "interaction_state": doc["interaction_state"]}
        self.set_geometry(wrapped)
        self.reject("schema_version")

    def test_clean_flag_must_be_true_at_top_level(self) -> None:
        for value in (False, 1, None):
            with self.subTest(value=value):
                doc = geometry_document()
                doc["require_clean_interaction_state"] = value
                self.set_geometry(doc)
                self.reject("require_clean_interaction_state")
        doc = geometry_document()
        del doc["require_clean_interaction_state"]
        doc["interaction_state"]["require_clean_interaction_state"] = True
        self.set_geometry(doc)
        self.reject("require_clean_interaction_state")

    def test_each_interaction_field_must_exist(self) -> None:
        for field in verifier.INTERACTION_FIELDS:
            with self.subTest(field=field):
                doc = geometry_document()
                del doc["interaction_state"][field]
                self.set_geometry(doc)
                self.reject(field)

    def test_each_zero_field_rejects_boolean_and_float(self) -> None:
        for field in verifier.CLEAN_ZERO_FIELDS:
            for value in (False, 0.0):
                with self.subTest(field=field, value=value):
                    doc = geometry_document()
                    doc["interaction_state"][field] = value
                    self.set_geometry(doc)
                    self.reject(field)

    def test_logical_geometry_accepts_int_or_float(self) -> None:
        doc = geometry_document()
        for field in ("configured_font_size", "pixels_per_point"):
            doc[field] = int(doc[field])
        preview = doc["preview_geometry"]
        for field in ("scroll_y", "content_top_y"):
            preview[field] = int(preview[field])
        preview["viewport"] = {key: int(value) for key, value in preview["viewport"].items()}
        self.set_geometry(doc)
        self.assertTrue(self.verify_preserving_inputs()["provenance_verified"])

    def test_logical_geometry_rejects_boolean_nan_and_mismatch(self) -> None:
        paths = [
            ("configured_font_size",), ("pixels_per_point",),
            ("preview_geometry", "scroll_y"), ("preview_geometry", "content_top_y"),
            *(("preview_geometry", "viewport", key) for key in ("x", "y", "width", "height")),
        ]
        for path in paths:
            for value in (False, float("nan"), 999.0):
                with self.subTest(path=path, value=value):
                    doc = geometry_document()
                    target = doc
                    for key in path[:-1]:
                        target = target[key]
                    target[path[-1]] = value
                    self.set_geometry(doc)
                    self.reject("finite|numeric constant|manifest contract")

    def test_physical_geometry_requires_integers(self) -> None:
        for group, keys in (("physical_crop", ("x", "y", "width", "height")), ("full_screenshot", ("width", "height"))):
            for key in keys:
                for value in (False, 0.0):
                    with self.subTest(group=group, key=key, value=value):
                        doc = geometry_document()
                        doc["preview_geometry"][group][key] = value
                        self.set_geometry(doc)
                        self.reject("must be an integer")

    def test_output_name_is_required(self) -> None:
        doc = geometry_document()
        del doc["preview_geometry"]["full_screenshot"]["output_name"]
        self.set_geometry(doc)
        self.reject("output_name")

    def test_manifest_logical_geometry_rejects_boolean(self) -> None:
        self.declaration["geometry_contract"]["scroll_y"] = False
        self.write_manifest()
        self.reject("finite number")
