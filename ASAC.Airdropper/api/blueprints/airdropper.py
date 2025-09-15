from flask import Blueprint, jsonify, request, abort
from ..decorators import expect_header_key
from ..services.service_instances import airdropper_service

airdropper_blueprint = Blueprint("airdropper", __name__)


@airdropper_blueprint.route("/update-holdings", methods=["POST"])
@expect_header_key
def update_holdings():
    airdropper_service.update_state()
    return jsonify("ok")


@airdropper_blueprint.route("/airdrop", methods=["POST"])
@expect_header_key
def airdrop():
    airdropper_service.airdrop()
    return jsonify("ok")
